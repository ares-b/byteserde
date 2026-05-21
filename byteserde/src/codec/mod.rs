use crate::ByteSerdeResult;
use bytes::BytesMut;

mod base64;
mod base58;

pub trait Encoder: Sized {
    fn encode(bytes: &[u8]) -> Option<Self>;
}

pub trait Decoder {
    fn decode(&self, buf: &mut BytesMut) -> ByteSerdeResult<()>;
}

pub use base64::Base64;
pub use base58::Base58;