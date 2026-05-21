//! Wire framing: every message is prefixed with a fixed 10-byte header so that
//! receivers can detect version mismatches and corrupt streams before touching
//! the payload.
//!
//! Layout (10-byte header):
//! ```text
//! [Magic: 4 B "BSR\0"] [Version: 2 B u16 LE] [Length: 4 B u32 LE] [Payload: N B]
//! ```

use bytes::{Buf, BufMut, Bytes, BytesMut};
use crate::{ByteSerdeResult, BytesSerdeError, Serializer, Deserializer};

/// `b"BSR\0"` — ByteSeRde magic, used to detect alien or truncated data.
pub const FRAME_MAGIC: [u8; 4] = *b"BSR\0";

pub const FRAME_VERSION: u16 = 1;

pub const FRAME_HEADER_SIZE: usize = 10;

#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
    pub version: u16,
    pub payload: Bytes,
}

impl Frame {
    pub fn new(payload: impl Into<Bytes>) -> Self {
        Self { version: FRAME_VERSION, payload: payload.into() }
    }

    #[inline]
    pub fn is_current_version(&self) -> bool {
        self.version == FRAME_VERSION
    }
}

impl Serializer for Frame {
    fn serialize(&self, buf: &mut BytesMut) -> ByteSerdeResult<()> {
        let payload_len = u32::try_from(self.payload.len())
            .map_err(|_| BytesSerdeError::InvalidData)?;
        buf.reserve(FRAME_HEADER_SIZE + self.payload.len());
        buf.put_slice(&FRAME_MAGIC);
        buf.put_u16_le(self.version);
        buf.put_u32_le(payload_len);
        buf.put_slice(&self.payload);
        Ok(())
    }
}

impl Deserializer for Frame {
    fn deserialize(buf: &mut BytesMut) -> ByteSerdeResult<Option<Self>> {
        if buf.len() < FRAME_HEADER_SIZE {
            return Ok(None);
        }

        if &buf[0..4] != &FRAME_MAGIC {
            return Err(BytesSerdeError::InvalidData);
        }

        let version = u16::from_le_bytes([buf[4], buf[5]]);
        let payload_len = u32::from_le_bytes([buf[6], buf[7], buf[8], buf[9]]) as usize;

        if buf.len() < FRAME_HEADER_SIZE + payload_len {
            return Ok(None);
        }

        buf.advance(FRAME_HEADER_SIZE);
        let payload = buf.split_to(payload_len).freeze();

        Ok(Some(Frame { version, payload }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytes::BytesMut;

    fn round_trip(payload: &[u8]) -> Frame {
        let frame = Frame::new(Bytes::copy_from_slice(payload));
        let mut buf = BytesMut::new();
        frame.serialize(&mut buf).unwrap();
        Frame::deserialize(&mut buf).unwrap().unwrap()
    }

    #[test]
    fn test_roundtrip_empty_payload() {
        let decoded = round_trip(b"");
        assert_eq!(decoded.version, FRAME_VERSION);
        assert_eq!(&decoded.payload[..], b"");
    }

    #[test]
    fn test_roundtrip_payload() {
        let decoded = round_trip(b"hello world");
        assert_eq!(&decoded.payload[..], b"hello world");
    }

    #[test]
    fn test_header_size() {
        let frame = Frame::new(Bytes::from_static(b"data"));
        let mut buf = BytesMut::new();
        frame.serialize(&mut buf).unwrap();
        assert_eq!(buf.len(), FRAME_HEADER_SIZE + 4);
    }

    #[test]
    fn test_magic_in_wire_bytes() {
        let frame = Frame::new(Bytes::new());
        let mut buf = BytesMut::new();
        frame.serialize(&mut buf).unwrap();
        assert_eq!(&buf[0..4], b"BSR\0");
    }

    #[test]
    fn test_version_in_wire_bytes() {
        let frame = Frame::new(Bytes::new());
        let mut buf = BytesMut::new();
        frame.serialize(&mut buf).unwrap();
        let ver = u16::from_le_bytes([buf[4], buf[5]]);
        assert_eq!(ver, FRAME_VERSION);
    }

    #[test]
    fn test_incomplete_header_returns_none() {
        let mut buf = BytesMut::from(&b"BSR\0\x01\x00"[..]);
        let result = Frame::deserialize(&mut buf).unwrap();
        assert!(result.is_none());
        assert_eq!(buf.len(), 6);
    }

    #[test]
    fn test_incomplete_payload_returns_none() {
        let frame = Frame::new(Bytes::from_static(b"hello"));
        let mut buf = BytesMut::new();
        frame.serialize(&mut buf).unwrap();
        buf.truncate(buf.len() - 2);

        let before = buf.len();
        let result = Frame::deserialize(&mut buf).unwrap();
        assert!(result.is_none());
        assert_eq!(buf.len(), before);
    }

    #[test]
    fn test_wrong_magic_returns_err() {
        let mut buf = BytesMut::from(&b"XXXX\x01\x00\x00\x00\x00\x00"[..]);
        let result = Frame::deserialize(&mut buf);
        assert!(result.is_err());
    }

    #[test]
    fn test_is_current_version() {
        let frame = Frame::new(Bytes::new());
        assert!(frame.is_current_version());

        let old = Frame { version: 0, payload: Bytes::new() };
        assert!(!old.is_current_version());
    }

    #[test]
    fn test_new_with_vec() {
        let frame = Frame::new(vec![1u8, 2, 3]);
        assert_eq!(&frame.payload[..], &[1, 2, 3]);
    }

    #[test]
    fn test_buffer_consumed_after_decode() {
        let frame = Frame::new(Bytes::from_static(b"payload"));
        let mut buf = BytesMut::new();
        frame.serialize(&mut buf).unwrap();

        Frame::deserialize(&mut buf).unwrap().unwrap();
        assert!(buf.is_empty());
    }

    #[test]
    fn test_large_payload() {
        let payload = vec![0xAB_u8; 65536];
        let decoded = round_trip(&payload);
        assert_eq!(&decoded.payload[..], &payload[..]);
    }
}
