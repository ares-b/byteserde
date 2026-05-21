pub use bytes::{Bytes, BytesMut, Buf};

mod constants;
mod serializer;
mod deserializer;
mod error;
mod pool;
mod codec;
pub mod frame;

pub use error::BytesSerdeError;
pub use serializer::Serializer;
pub use deserializer::Deserializer;
pub use codec::{Encoder, Decoder, Base64, Base58};
pub use pool::{BufferPool, BufferPoolStats, BufferSerdeBufferPoolStatsSnapshot, PooledBuffer};
pub use frame::{Frame, FRAME_MAGIC, FRAME_VERSION, FRAME_HEADER_SIZE};
pub type ByteSerdeResult<T> = Result<T, BytesSerdeError>;
