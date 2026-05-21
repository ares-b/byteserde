use bytes::BytesMut;
use crossbeam_queue::ArrayQueue;
use std::ops::{Deref, DerefMut};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::{Serializer, Deserializer, Encoder, Decoder, ByteSerdeResult};

// PooledBuffer

/// A `BytesMut` that automatically returns itself to the originating `BufferPool`
/// when dropped. Buffers whose capacity exceeds `max_capacity` are discarded
/// instead, preventing a single large message from permanently inflating the pool.
///
/// Implements `Deref<Target = BytesMut>` and `DerefMut`, so every `BytesMut`
/// method is available without boilerplate.
pub struct PooledBuffer {
    inner: Option<BytesMut>,
    pool: Arc<ArrayQueue<BytesMut>>,
    max_capacity: usize,
    stats: Arc<BufferPoolStats>,
}

impl PooledBuffer {
    fn new(
        buf: BytesMut,
        pool: Arc<ArrayQueue<BytesMut>>,
        max_capacity: usize,
        stats: Arc<BufferPoolStats>,
    ) -> Self {
        Self { inner: Some(buf), pool, max_capacity, stats }
    }

    pub fn into_bytes(mut self) -> BytesMut {
        self.inner.take().expect("PooledBuffer already consumed")
    }
}

impl Drop for PooledBuffer {
    fn drop(&mut self) {
        if let Some(mut buf) = self.inner.take() {
            if buf.capacity() <= self.max_capacity {
                buf.clear();
                match self.pool.push(buf) {
                    Ok(()) => self.stats.record_return(),
                    Err(_) => self.stats.record_drop(),
                }
            } else {
                self.stats.record_drop();
            }
        }
    }
}

impl Deref for PooledBuffer {
    type Target = BytesMut;
    #[inline(always)]
    fn deref(&self) -> &BytesMut {
        self.inner.as_ref().expect("PooledBuffer already consumed")
    }
}

impl DerefMut for PooledBuffer {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut BytesMut {
        self.inner.as_mut().expect("PooledBuffer already consumed")
    }
}

impl AsRef<[u8]> for PooledBuffer {
    #[inline(always)]
    fn as_ref(&self) -> &[u8] {
        self
    }
}

impl AsMut<BytesMut> for PooledBuffer {
    #[inline(always)]
    fn as_mut(&mut self) -> &mut BytesMut {
        self
    }
}

// BufferPool

pub struct BufferPool {
    pool: Arc<ArrayQueue<BytesMut>>,
    buffer_capacity: usize,
    max_buffer_capacity: usize,
    stats: Arc<BufferPoolStats>,
}

impl BufferPool {
    pub fn new(buffer_capacity: usize, max_pool_size: usize) -> Self {
        Self::with_max_buffer_capacity(buffer_capacity, max_pool_size, usize::MAX)
    }

    pub fn with_max_buffer_capacity(
        buffer_capacity: usize,
        max_pool_size: usize,
        max_buffer_capacity: usize,
    ) -> Self {
        assert!(max_pool_size > 0, "Pool size must be greater than 0");
        Self {
            pool: Arc::new(ArrayQueue::new(max_pool_size)),
            buffer_capacity,
            max_buffer_capacity,
            stats: Arc::new(BufferPoolStats::new()),
        }
    }

    #[inline(always)]
    pub fn acquire(&self) -> PooledBuffer {
        let buf = match self.pool.pop() {
            Some(buf) => {
                self.stats.record_hit();
                buf
            }
            None => {
                self.stats.record_miss();
                BytesMut::with_capacity(self.buffer_capacity)
            }
        };
        PooledBuffer::new(buf, Arc::clone(&self.pool), self.max_buffer_capacity, Arc::clone(&self.stats))
    }

    #[inline(always)]
    pub fn release(&self, _buffer: PooledBuffer) {}
}

impl BufferPool {
    /// Serializes `item` into a pooled buffer
    /// The caller must drop (or explicitly [`release`](Self::release)) the returned [`PooledBuffer`] once it is no longer needed
    #[inline(always)]
    pub fn serialize<T: Serializer>(&self, item: &T) -> ByteSerdeResult<PooledBuffer> {
        let mut buffer = self.acquire();
        item.serialize(&mut *buffer)?;
        Ok(buffer)
    }

    /// Deserializes `T` from `buffer`, then returns the buffer to the pool.
    ///
    /// * `Ok(Some(v))` — decoded successfully
    /// * `Ok(None)` — not enough bytes; buffer was still returned to the pool
    /// * `Err(e)` — corrupt data; buffer was still returned to the pool
    #[inline(always)]
    pub fn deserialize<T: Deserializer>(&self, mut buffer: PooledBuffer) -> ByteSerdeResult<Option<T>> {
        T::deserialize(&mut *buffer)
    }
}

impl BufferPool {
    #[inline(always)]
    pub fn encode<T: Encoder>(&self, buffer: PooledBuffer) -> Option<T> {
        T::encode(&buffer[..])
    }

    #[inline(always)]
    pub fn decode<T: Decoder>(&self, item: &T) -> ByteSerdeResult<PooledBuffer> {
        let mut buffer = self.acquire();
        item.decode(&mut *buffer)?;
        Ok(buffer)
    }
}

impl BufferPool {
    pub fn stats(&self) -> Arc<BufferPoolStats> {
        Arc::clone(&self.stats)
    }

    pub fn stats_snapshot(&self) -> BufferSerdeBufferPoolStatsSnapshot {
        self.stats.snapshot()
    }

    pub fn current_size(&self) -> usize {
        self.pool.len()
    }

    pub fn capacity(&self) -> usize {
        self.pool.capacity()
    }

    pub fn utilization(&self) -> f64 {
        self.current_size() as f64 / self.capacity() as f64
    }

    pub fn reset_stats(&self) {
        self.stats.reset();
    }
}

impl Default for BufferPool {
    fn default() -> Self {
        Self::new(4096, 10)
    }
}

// Metriucs

#[derive(Debug)]
pub struct BufferPoolStats {
    hits: AtomicU64,
    misses: AtomicU64,
    returns: AtomicU64,
    drops: AtomicU64,
}

impl BufferPoolStats {
    pub fn new() -> Self {
        Self {
            hits: AtomicU64::new(0),
            misses: AtomicU64::new(0),
            returns: AtomicU64::new(0),
            drops: AtomicU64::new(0),
        }
    }

    #[inline(always)]
    pub fn record_hit(&self) {
        self.hits.fetch_add(1, Ordering::Relaxed);
    }

    #[inline(always)]
    pub fn record_miss(&self) {
        self.misses.fetch_add(1, Ordering::Relaxed);
    }

    #[inline(always)]
    pub fn record_return(&self) {
        self.returns.fetch_add(1, Ordering::Relaxed);
    }

    #[inline(always)]
    pub fn record_drop(&self) {
        self.drops.fetch_add(1, Ordering::Relaxed);
    }

    pub fn hit_rate(&self) -> f64 {
        let hits = self.hits.load(Ordering::Relaxed) as f64;
        let misses = self.misses.load(Ordering::Relaxed) as f64;
        let total = hits + misses;
        if total == 0.0 { 0.0 } else { hits / total }
    }

    pub fn return_success_rate(&self) -> f64 {
        let returns = self.returns.load(Ordering::Relaxed) as f64;
        let drops = self.drops.load(Ordering::Relaxed) as f64;
        let total = returns + drops;
        if total == 0.0 { 0.0 } else { returns / total }
    }

    pub fn reset(&self) {
        self.hits.store(0, Ordering::Relaxed);
        self.misses.store(0, Ordering::Relaxed);
        self.returns.store(0, Ordering::Relaxed);
        self.drops.store(0, Ordering::Relaxed);
    }

    pub fn snapshot(&self) -> BufferSerdeBufferPoolStatsSnapshot {
        BufferSerdeBufferPoolStatsSnapshot {
            hits: self.hits.load(Ordering::Relaxed),
            misses: self.misses.load(Ordering::Relaxed),
            returns: self.returns.load(Ordering::Relaxed),
            drops: self.drops.load(Ordering::Relaxed),
        }
    }
}

#[derive(Debug, Clone)]
pub struct BufferSerdeBufferPoolStatsSnapshot {
    pub hits: u64,
    pub misses: u64,
    pub returns: u64,
    pub drops: u64,
}

impl BufferSerdeBufferPoolStatsSnapshot {
    pub fn hit_rate(&self) -> f64 {
        let total = self.hits + self.misses;
        if total == 0 { 0.0 } else { self.hits as f64 / total as f64 }
    }

    pub fn return_success_rate(&self) -> f64 {
        let total = self.returns + self.drops;
        if total == 0 { 0.0 } else { self.returns as f64 / total as f64 }
    }

    pub fn total_requests(&self) -> u64 {
        self.hits + self.misses
    }

    pub fn total_returns(&self) -> u64 {
        self.returns + self.drops
    }
}

// Tests

#[cfg(test)]
mod tests {
    use super::*;
    use bytes::BytesMut;

    struct MockSerializer(Vec<u8>);
    struct MockDeserializer;
    struct MockEncoder;
    struct MockDecoder(Vec<u8>);

    impl Serializer for MockSerializer {
        fn serialize(&self, buffer: &mut BytesMut) -> ByteSerdeResult<()> {
            buffer.extend_from_slice(&self.0);
            Ok(())
        }
    }

    impl Deserializer for MockDeserializer {
        fn deserialize(buffer: &mut BytesMut) -> ByteSerdeResult<Option<Self>> {
            if !buffer.is_empty() {
                Ok(Some(MockDeserializer))
            } else {
                Ok(None)
            }
        }
    }

    impl Encoder for MockEncoder {
        fn encode(bytes: &[u8]) -> Option<Self> {
            if !bytes.is_empty() { Some(MockEncoder) } else { None }
        }
    }

    impl Decoder for MockDecoder {
        fn decode(&self, buffer: &mut BytesMut) -> ByteSerdeResult<()> {
            buffer.extend_from_slice(&self.0);
            Ok(())
        }
    }

    #[test]
    fn test_buffer_pool_new() {
        let pool = BufferPool::new(1024, 5);
        assert_eq!(pool.buffer_capacity, 1024);
        assert_eq!(pool.capacity(), 5);
        assert_eq!(pool.current_size(), 0);
    }

    #[test]
    #[should_panic(expected = "Pool size must be greater than 0")]
    fn test_buffer_pool_new_zero_size_panics() {
        BufferPool::new(1024, 0);
    }

    #[test]
    fn test_buffer_pool_default() {
        let pool = BufferPool::default();
        assert_eq!(pool.buffer_capacity, 4096);
        assert_eq!(pool.capacity(), 10);
    }

    #[test]
    fn test_with_max_buffer_capacity() {
        let pool = BufferPool::with_max_buffer_capacity(1024, 5, 2048);
        assert_eq!(pool.buffer_capacity, 1024);
        assert_eq!(pool.max_buffer_capacity, 2048);
    }

    #[test]
    fn test_acquire_miss_on_empty_pool() {
        let pool = BufferPool::new(1024, 5);
        let buffer = pool.acquire();

        assert_eq!(buffer.capacity(), 1024);
        assert_eq!(pool.stats().snapshot().misses, 1);
        assert_eq!(pool.stats().snapshot().hits, 0);
    }

    #[test]
    fn test_release_and_acquire_hit() {
        let pool = BufferPool::new(1024, 5);
        let buffer = pool.acquire();
        pool.release(buffer);

        assert_eq!(pool.current_size(), 1);
        assert_eq!(pool.stats().snapshot().returns, 1);

        let _buffer2 = pool.acquire();
        assert_eq!(pool.stats().snapshot().hits, 1);
        assert_eq!(pool.current_size(), 0);
    }

    #[test]
    fn test_drop_returns_buffer() {
        let pool = BufferPool::new(1024, 5);
        {
            let _buf = pool.acquire();
            assert_eq!(pool.current_size(), 0);
        }
        assert_eq!(pool.current_size(), 1);
        assert_eq!(pool.stats().snapshot().returns, 1);
    }

    #[test]
    fn test_release_clears_buffer() {
        let pool = BufferPool::new(1024, 5);
        let mut buffer = pool.acquire();
        buffer.extend_from_slice(b"test data");
        assert!(!buffer.is_empty());

        pool.release(buffer);
        let buffer2 = pool.acquire();
        assert!(buffer2.is_empty());
    }

    #[test]
    fn test_release_to_full_pool_drops_buffer() {
        let pool = BufferPool::new(1024, 1);

        let buffer1 = pool.acquire();
        pool.release(buffer1);

        let buffer2 = pool.acquire();
        let buffer3 = pool.acquire();

        pool.release(buffer2);
        pool.release(buffer3);

        assert_eq!(pool.stats().snapshot().drops, 1);
        assert_eq!(pool.stats().snapshot().returns, 2);
    }

    #[test]
    fn test_oversized_buffer_discarded() {
        let pool = BufferPool::with_max_buffer_capacity(1024, 5, 512);

        let buf = pool.acquire(); 
        pool.release(buf);

        assert_eq!(pool.stats().snapshot().drops, 1);
        assert_eq!(pool.stats().snapshot().returns, 0);
        assert_eq!(pool.current_size(), 0);
    }

    #[test]
    fn test_into_bytes_does_not_return_to_pool() {
        let pool = BufferPool::new(1024, 5);
        let buf = pool.acquire();
        let _raw = buf.into_bytes();

        assert_eq!(pool.current_size(), 0);
        assert_eq!(pool.stats().snapshot().returns, 0);
        assert_eq!(pool.stats().snapshot().drops, 0);
    }

    #[test]
    fn test_utilization() {
        let pool = BufferPool::new(1024, 4);
        assert_eq!(pool.utilization(), 0.0);

        let buffer1 = pool.acquire();
        let buffer2 = pool.acquire();
        pool.release(buffer1);
        pool.release(buffer2);

        assert_eq!(pool.utilization(), 0.5);
    }

    #[test]
    fn test_serialize() {
        let pool = BufferPool::new(1024, 5);
        let serializer = MockSerializer(vec![1, 2, 3, 4]);

        let result = pool.serialize(&serializer);
        assert!(result.is_ok());
        let buffer = result.unwrap();
        assert_eq!(&buffer[..], &[1, 2, 3, 4]);
    }

    #[test]
    fn test_serialize_auto_release() {
        let pool = BufferPool::new(1024, 5);
        {
            let _ = pool.serialize(&MockSerializer(vec![1])).unwrap();
        }
        assert_eq!(pool.stats().snapshot().returns, 1);
    }

    #[test]
    fn test_deserialize_success() {
        let pool = BufferPool::new(1024, 5);
        let mut buffer = pool.acquire();
        buffer.extend_from_slice(b"test");

        let result = pool.deserialize::<MockDeserializer>(buffer);
        assert!(result.unwrap().is_some());
        assert_eq!(pool.stats().snapshot().returns, 1);
    }

    #[test]
    fn test_deserialize_failure() {
        let pool = BufferPool::new(1024, 5);
        let buffer = pool.acquire();

        let result = pool.deserialize::<MockDeserializer>(buffer);
        assert!(result.unwrap().is_none());
        assert_eq!(pool.stats().snapshot().returns, 1);
    }

    #[test]
    fn test_encode_success() {
        let pool = BufferPool::new(1024, 5);
        let mut buffer = pool.acquire();
        buffer.extend_from_slice(b"test");

        let result: Option<MockEncoder> = pool.encode(buffer);
        assert!(result.is_some());
        assert_eq!(pool.stats().snapshot().returns, 1);
    }

    #[test]
    fn test_decode() {
        let pool = BufferPool::new(1024, 5);
        let decoder = MockDecoder(vec![5, 6, 7, 8]);

        let result = pool.decode(&decoder);
        assert!(result.is_ok());
        let buffer = result.unwrap();
        assert_eq!(&buffer[..], &[5, 6, 7, 8]);
    }

    #[test]
    fn test_deref_mut() {
        let pool = BufferPool::new(1024, 5);
        let mut buf = pool.acquire();
        buf.extend_from_slice(b"hello");
        assert_eq!(&buf[..], b"hello");
    }

    #[test]
    fn test_as_ref() {
        let pool = BufferPool::new(1024, 5);
        let mut buf = pool.acquire();
        buf.extend_from_slice(b"world");
        let slice: &[u8] = buf.as_ref();
        assert_eq!(slice, b"world");
    }

    #[test]
    fn test_stats_new() {
        let stats = BufferPoolStats::new();
        assert_eq!(stats.hits.load(Ordering::Relaxed), 0);
        assert_eq!(stats.misses.load(Ordering::Relaxed), 0);
        assert_eq!(stats.returns.load(Ordering::Relaxed), 0);
        assert_eq!(stats.drops.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn test_stats_recording() {
        let stats = BufferPoolStats::new();

        stats.record_hit();
        stats.record_miss();
        stats.record_return();
        stats.record_drop();

        assert_eq!(stats.hits.load(Ordering::Relaxed), 1);
        assert_eq!(stats.misses.load(Ordering::Relaxed), 1);
        assert_eq!(stats.returns.load(Ordering::Relaxed), 1);
        assert_eq!(stats.drops.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn test_stats_hit_rate() {
        let stats = BufferPoolStats::new();

        assert_eq!(stats.hit_rate(), 0.0);

        stats.record_hit();
        stats.record_hit();
        stats.record_miss();

        assert!((stats.hit_rate() - 2.0 / 3.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_stats_return_success_rate() {
        let stats = BufferPoolStats::new();

        assert_eq!(stats.return_success_rate(), 0.0);

        stats.record_return();
        stats.record_return();
        stats.record_drop();

        assert!((stats.return_success_rate() - 2.0 / 3.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_stats_reset() {
        let stats = BufferPoolStats::new();

        stats.record_hit();
        stats.record_miss();
        stats.record_return();
        stats.record_drop();

        stats.reset();

        assert_eq!(stats.hits.load(Ordering::Relaxed), 0);
        assert_eq!(stats.misses.load(Ordering::Relaxed), 0);
        assert_eq!(stats.returns.load(Ordering::Relaxed), 0);
        assert_eq!(stats.drops.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn test_stats_snapshot() {
        let stats = BufferPoolStats::new();

        stats.record_hit();
        stats.record_miss();
        stats.record_return();
        stats.record_drop();

        let snapshot = stats.snapshot();

        assert_eq!(snapshot.hits, 1);
        assert_eq!(snapshot.misses, 1);
        assert_eq!(snapshot.returns, 1);
        assert_eq!(snapshot.drops, 1);
    }

    #[test]
    fn test_snapshot_hit_rate() {
        let snapshot = BufferSerdeBufferPoolStatsSnapshot {
            hits: 3,
            misses: 2,
            returns: 0,
            drops: 0,
        };

        assert!((snapshot.hit_rate() - 0.6).abs() < f64::EPSILON);

        let zero_snapshot = BufferSerdeBufferPoolStatsSnapshot {
            hits: 0,
            misses: 0,
            returns: 0,
            drops: 0,
        };
        assert_eq!(zero_snapshot.hit_rate(), 0.0);
    }

    #[test]
    fn test_snapshot_return_success_rate() {
        let snapshot = BufferSerdeBufferPoolStatsSnapshot {
            hits: 0,
            misses: 0,
            returns: 4,
            drops: 1,
        };

        assert!((snapshot.return_success_rate() - 0.8).abs() < f64::EPSILON);

        let zero_snapshot = BufferSerdeBufferPoolStatsSnapshot {
            hits: 0,
            misses: 0,
            returns: 0,
            drops: 0,
        };
        assert_eq!(zero_snapshot.return_success_rate(), 0.0);
    }

    #[test]
    fn test_snapshot_totals() {
        let snapshot = BufferSerdeBufferPoolStatsSnapshot {
            hits: 5,
            misses: 3,
            returns: 7,
            drops: 2,
        };

        assert_eq!(snapshot.total_requests(), 8);
        assert_eq!(snapshot.total_returns(), 9);
    }

    #[test]
    fn test_pool_stats_reference() {
        let pool = BufferPool::new(1024, 5);
        let stats_handle = pool.stats();

        pool.acquire(); 
        assert_eq!(stats_handle.misses.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn test_reset_stats_through_pool() {
        let pool = BufferPool::new(1024, 5);

        drop(pool.acquire());
        assert_eq!(pool.stats().snapshot().misses, 1);

        pool.reset_stats();
        assert_eq!(pool.stats().snapshot().misses, 0);
    }

    #[test]
    fn test_concurrent_basic_operations() {
        use std::thread;

        let pool = BufferPool::new(1024, 10);
        let pool_clone = Arc::new(pool);

        let handles: Vec<_> = (0..4)
            .map(|_| {
                let pool = Arc::clone(&pool_clone);
                thread::spawn(move || {
                    for _ in 0..100 {
                        let buffer = pool.acquire();
                        pool.release(buffer);
                    }
                })
            })
            .collect();

        for handle in handles {
            handle.join().unwrap();
        }

        let snapshot = pool_clone.stats().snapshot();
        assert_eq!(snapshot.total_requests(), 400);
        assert_eq!(snapshot.total_returns(), 400);
    }
}
