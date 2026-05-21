use std::{hint::black_box};
use criterion::{criterion_group, criterion_main, Criterion, BatchSize, Throughput};
use bytes::BytesMut;
use byteserde::{BufferPool, Serializer, Deserializer};

macro_rules! bench_serialize_compare {
    ($type:ty, $value:expr, $group:ident) => {
        paste::paste! {
            fn [<bench_serialize_compare_ $group>](c: &mut Criterion) {
                let mut group = c.benchmark_group(stringify!([<bench_serialize_ $group>]));

                let pool = BufferPool::new(4096, 1);
                let pool_buffer = pool.acquire();
                pool.release(pool_buffer);

                let buffer = BytesMut::with_capacity(4096);

                let data: $type = $value;
                let serialized_size = {
                    let mut temp_buffer = BytesMut::with_capacity(4096);
                    data.serialize(&mut temp_buffer).unwrap();
                    temp_buffer.len() as u64
                };
                group.throughput(Throughput::Bytes(serialized_size));

                group.bench_function("bytesmut", |b| b.iter_batched(
                    || { buffer.clone() },
                    | mut buffer | black_box(&data).serialize(&mut buffer).unwrap(),
                    BatchSize::SmallInput
                    
                ));
                
                group.bench_function("pool", |b| b.iter(||{ 
                    let buff = pool.serialize(black_box(&data)).unwrap();
                    pool.release(buff);
                }));
                
                group.finish();
            }
        }
    };
}


macro_rules! bench_deserialize_compare {
    ($type:ty, $value:expr, $group:ident) => {
        paste::paste! {
            fn [<bench_deserialize_compare_ $group>](c: &mut Criterion) {
                let data: $type = $value;
                let pool = BufferPool::new(0, 1);
                let mut group = c.benchmark_group(stringify!([<bench_deserialize_ $group>]));
                
                let serialized_size = {
                    let mut temp_buffer = BytesMut::new();
                    data.serialize(&mut temp_buffer).unwrap();
                    temp_buffer.len() as u64
                };
                
                group.throughput(Throughput::Bytes(serialized_size));

                group.bench_function("direct", |b| b.iter_batched(
                    || {
                        let mut buffer = BytesMut::new();
                        data.serialize(&mut buffer).unwrap();
                        buffer
                    },
                    |mut buf| black_box(<$type>::deserialize(&mut buf)),
                    BatchSize::SmallInput
                ));
                
                group.bench_function("pool", |b| b.iter_batched(
                    || {
                        let buffer = pool.serialize(&data).unwrap();
                        buffer
                    },
                    |buffer| black_box(pool.deserialize::<$type>(buffer)),
                    BatchSize::SmallInput
                ));
                
                group.finish();
            }
        }
    };
}

// Generate serialize + deserialize benchmarks for all primitive types
bench_serialize_compare!(u8, 42u8, u8);
bench_deserialize_compare!(u8, 42u8, u8);

bench_serialize_compare!(bool, true, bool);
bench_deserialize_compare!(bool, true, bool);

bench_serialize_compare!(u16, 12345u16, u16);
bench_deserialize_compare!(u16, 12345u16, u16);

bench_serialize_compare!(u32, 123456789u32, u32);
bench_deserialize_compare!(u32, 123456789u32, u32);

bench_serialize_compare!(u64, 1234567890123456789u64, u64);
bench_deserialize_compare!(u64, 1234567890123456789u64, u64);

bench_serialize_compare!(u128, 123456789012345678901234567890123456789u128, u128);
bench_deserialize_compare!(u128, 123456789012345678901234567890123456789u128, u128);

bench_serialize_compare!(i8, -42i8, i8);
bench_deserialize_compare!(i8, -42i8, i8);

bench_serialize_compare!(i16, -12345i16, i16);
bench_deserialize_compare!(i16, -12345i16, i16);

bench_serialize_compare!(i32, -123456789i32, i32);
bench_deserialize_compare!(i32, -123456789i32, i32);

bench_serialize_compare!(i64, -1234567890123456789i64, i64);
bench_deserialize_compare!(i64, -1234567890123456789i64, i64);

bench_serialize_compare!(i128, -123456789012345678901234567890123456789i128, i128);
bench_deserialize_compare!(i128, -123456789012345678901234567890123456789i128, i128);

bench_serialize_compare!(f32, 3.14159f32, f32);
bench_deserialize_compare!(f32, 3.14159f32, f32);

bench_serialize_compare!(f64, 3.141592653589793f64, f64);
bench_deserialize_compare!(f64, 3.141592653589793f64, f64);

// String and bytes benchmarks
bench_serialize_compare!(String, "Hello, world! This is a test string for HFT serialization.".to_string(), string);
bench_deserialize_compare!(String, "Hello, world! This is a test string for HFT serialization.".to_string(), string);

bench_serialize_compare!(Vec<u8>, vec![0u8, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15], vec_u8);
bench_deserialize_compare!(Vec<u8>, vec![0u8, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15], vec_u8);

// Serialize-only benchmarks for slice types
bench_serialize_compare!(&[u8], &[0u8, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15][..], slice_u8);

fn bench_serde_buffer_creation(c: &mut Criterion) {
    let mut group = c.benchmark_group("buffer_creation");
    
    group.bench_function("bytesmut", |b| {
        b.iter(|| black_box(BytesMut::with_capacity(4096)))
    });

    group.bench_function("pool_empty", |b| {
        b.iter(|| {
            let pool= BufferPool::new(4096, 1);
            let buffer = pool.acquire();
            pool.release(buffer);
        })
    });

    let pool= BufferPool::new(4096, 1);
    let pool_buffer = pool.acquire();
    pool.release(pool_buffer);

    group.bench_function("pool_prewarmed", |b| {
        b.iter(|| {
            let buffer = pool.acquire();
            pool.release(buffer);
        })
    });
    
    group.finish();
}

criterion_group!(
    serialize_compare,
    bench_serialize_compare_u8,
    bench_serialize_compare_bool,
    bench_serialize_compare_u16,
    bench_serialize_compare_u32,
    bench_serialize_compare_u64,
    bench_serialize_compare_u128,
    bench_serialize_compare_i8,
    bench_serialize_compare_i16,
    bench_serialize_compare_i32,
    bench_serialize_compare_i64,
    bench_serialize_compare_i128,
    bench_serialize_compare_f32,
    bench_serialize_compare_f64,
    bench_serialize_compare_string,
    bench_serialize_compare_vec_u8,
    bench_serialize_compare_slice_u8
);

criterion_group!(
    deserialize_compare,
    bench_deserialize_compare_u8,
    bench_deserialize_compare_bool,
    bench_deserialize_compare_u16,
    bench_deserialize_compare_u32,
    bench_deserialize_compare_u64,
    bench_deserialize_compare_u128,
    bench_deserialize_compare_i8,
    bench_deserialize_compare_i16,
    bench_deserialize_compare_i32,
    bench_deserialize_compare_i64,
    bench_deserialize_compare_i128,
    bench_deserialize_compare_f32,
    bench_deserialize_compare_f64,
    bench_deserialize_compare_string,
    bench_deserialize_compare_vec_u8
);

criterion_group!(
    serde_buffer_creation,
    bench_serde_buffer_creation
);

criterion_main!(
    serialize_compare,
    deserialize_compare,
    serde_buffer_creation,
);