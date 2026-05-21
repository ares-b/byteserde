# byteserde

Binary serialization for Rust. Fast, minimal, no reflection.

## Crates

- **`byteserde`** - core traits and runtime
- **`byteserde_derive`** - `#[derive(Serializer, Deserializer)]` proc macros

## Core traits

```rust
pub trait Serializer {
    fn serialize(&self, buf: &mut BytesMut) -> ByteSerdeResult<()>;
}

pub trait Deserializer: Sized {
    fn deserialize(buf: &mut BytesMut) -> ByteSerdeResult<Option<Self>>;
}
```

`Ok(None)` means the buffer has incomplete data (not an error). `Err(e)` means the data is corrupt.

## Derive

```rust
#[derive(Serializer, Deserializer)]
struct Point {
    x: f64,
    y: f64,
}

let mut buf = BytesMut::new();
Point { x: 1.0, y: 2.0 }.serialize(&mut buf).unwrap();

let p = Point::deserialize(&mut buf).unwrap().unwrap();
```

Structs and C-like enums are supported. Enum variants are tagged with their discriminant.

## Wire framing

`Frame` wraps any payload with a 10-byte header: magic `BSR\0`, version (u16 LE), payload length (u32 LE).

```rust
let frame = Frame::new(payload_bytes);
frame.serialize(&mut wire_buf).unwrap();

let frame = Frame::deserialize(&mut wire_buf).unwrap().unwrap();
// check frame.version before reading payload
```

## Buffer pool

`BufferPool` is an `Arc`-backed lock-free pool of reusable `BytesMut` buffers backed by `crossbeam::ArrayQueue`.

```rust
let pool = BufferPool::new(64, 32);
let mut buf = pool.acquire();   // PooledBuffer (RAII, returns on drop)
my_value.serialize(&mut buf).unwrap();
// buf returned to pool automatically when dropped
```

`pool.serialize(&value)` is a shorthand that acquires, serializes, and returns the buffer.

## Codecs

Base64 and Base58 encoders/decoders are available under `codec`.

## Supported types

`u8`, `u16`, `u32`, `u64`, `u128`, `i8`, `i16`, `i32`, `i64`, `i128`, `f32`, `f64`, `bool`, `char`, `String`, `Vec<u8>`, `Bytes`, `Option<T>`.

`bool` is strict: only `0x00` and `0x01` are valid on the wire.
