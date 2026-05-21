use std::fmt;
use bytes::{BytesMut, BufMut};
use crate::{constants, BytesSerdeError};
use super::{ByteSerdeResult, Encoder, Decoder};

#[derive(PartialEq, Debug)]
pub struct Base64(pub Vec<u8>);

impl Base64 {
    pub fn as_str(&self) -> Result<&str, BytesSerdeError> {
        str::from_utf8(&self.0).map_err(BytesSerdeError::Utf8Error)
    }
}

impl From<&str> for Base64 {
    fn from(s: &str) -> Self {
        Base64(s.as_bytes().to_vec())
    }
}

impl From<String> for Base64 {
    fn from(s: String) -> Self {
        Base64(s.into_bytes())
    }
}

impl From<Vec<u8>> for Base64 {
    fn from(v: Vec<u8>) -> Self {
        Base64(v)
    }
}

impl From<&[u8]> for Base64 {
    fn from(s: &[u8]) -> Self {
        Base64(s.to_vec())
    }
}

impl fmt::Display for Base64 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.as_str() {
            Ok(s) => write!(f, "{}", s),
            Err(_) => write!(f, "<invalid utf-8>"),
        }
    }
}

impl Encoder for Base64 {
    #[inline(always)]
    fn encode(bytes: &[u8]) -> Option<Self> {
        if bytes.is_empty() {
            return None;
        }

        let output_len = (bytes.len() / 3) * 4 + if bytes.len() % 3 != 0 { 4 } else { 0 };
        let mut output_buf = Vec::with_capacity(output_len);

        let mut iter = bytes.iter();

        while iter.len() >= 3 {
            let b1 = *iter.next().unwrap() as u32;
            let b2 = *iter.next().unwrap() as u32;
            let b3 = *iter.next().unwrap() as u32;

            let buffer = (b1 << 16) | (b2 << 8) | b3;

            output_buf.push(constants::BASE64_LOOKUP_TABLE[((buffer >> 18) & 0x3F) as usize]);
            output_buf.push(constants::BASE64_LOOKUP_TABLE[((buffer >> 12) & 0x3F) as usize]);
            output_buf.push(constants::BASE64_LOOKUP_TABLE[((buffer >> 6) & 0x3F) as usize]);
            output_buf.push(constants::BASE64_LOOKUP_TABLE[(buffer & 0x3F) as usize]);
        }

        if iter.len() == 2 {
            let b1 = *iter.next().unwrap() as u32;
            let b2 = *iter.next().unwrap() as u32;
            let buffer = (b1 << 16) | (b2 << 8);

            output_buf.push(constants::BASE64_LOOKUP_TABLE[((buffer >> 18) & 0x3F) as usize]);
            output_buf.push(constants::BASE64_LOOKUP_TABLE[((buffer >> 12) & 0x3F) as usize]);
            output_buf.push(constants::BASE64_LOOKUP_TABLE[((buffer >> 6) & 0x3F) as usize]);
            output_buf.push(b'=');
        } else if iter.len() == 1 {
            let b1 = *iter.next().unwrap() as u32;
            let buffer = b1 << 16;

            output_buf.push(constants::BASE64_LOOKUP_TABLE[((buffer >> 18) & 0x3F) as usize]);
            output_buf.push(constants::BASE64_LOOKUP_TABLE[((buffer >> 12) & 0x3F) as usize]);
            output_buf.push(b'=');
            output_buf.push(b'=');
        }

        Some(Base64(output_buf))
    }
}

impl Decoder for Base64 {
    fn decode(&self, buf: &mut BytesMut) -> ByteSerdeResult<()> {
        let data = &self.0;
        let start_len = buf.len();
        buf.reserve(data.len() / 4 * 3 + 3);

        let mut buffer: u32 = 0;
        let mut bits_collected: u8 = 0;

        for &byte in data {
            if byte == b'=' {
                continue;
            }

            let val = constants::BASE64_REVERSE_LOOKUP_TABLE[byte as usize];
            if val == u8::MAX {
                buf.truncate(start_len);
                return Err(BytesSerdeError::InvalidBase64Char(byte as char));
            }

            buffer = (buffer << 6) | val as u32;
            bits_collected += 6;

            if bits_collected >= 8 {
                bits_collected -= 8;
                buf.put_u8((buffer >> bits_collected) as u8);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytes::BytesMut;

    #[test]
    fn test_from_str() {
        let b64 = Base64::from("hello");
        assert_eq!(b64.0, b"hello");
    }

    #[test]
    fn test_from_string() {
        let b64 = Base64::from("hello".to_string());
        assert_eq!(b64.0, b"hello");
    }

    #[test]
    fn test_from_vec_u8() {
        let b64 = Base64::from(vec![1u8, 2, 3]);
        assert_eq!(b64.0, &[1, 2, 3]);
    }

    #[test]
    fn test_from_slice_u8() {
        let b64 = Base64::from(&[1u8, 2, 3][..]);
        assert_eq!(b64.0, &[1, 2, 3]);
    }

    #[test]
    fn test_as_str_valid() {
        let b64 = Base64::from("hello");
        assert_eq!(b64.as_str().unwrap(), "hello");
    }

    #[test]
    fn test_as_str_invalid_utf8() {
        let b64 = Base64(vec![0xFF, 0xFE]);
        assert!(b64.as_str().is_err());
    }

    #[test]
    fn test_display_valid() {
        let b64 = Base64::from("hello");
        assert_eq!(format!("{}", b64), "hello");
    }

    #[test]
    fn test_display_invalid_utf8() {
        let b64 = Base64(vec![0xFF, 0xFE]);
        assert_eq!(format!("{}", b64), "<invalid utf-8>");
    }

    #[test]
    fn test_encode_empty() {
        assert!(Base64::encode(&[]).is_none());
    }

    #[test]
    fn test_encode_single_byte() {
        let result = Base64::encode(&[b'A']).unwrap();
        assert_eq!(result.as_str().unwrap(), "QQ==");
    }

    #[test]
    fn test_encode_two_bytes() {
        let result = Base64::encode(&[b'A', b'B']).unwrap();
        assert_eq!(result.as_str().unwrap(), "QUI=");
    }

    #[test]
    fn test_encode_three_bytes() {
        let result = Base64::encode(&[b'A', b'B', b'C']).unwrap();
        assert_eq!(result.as_str().unwrap(), "QUJD");
    }

    #[test]
    fn test_encode_four_bytes() {
        let result = Base64::encode(&[b'A', b'B', b'C', b'D']).unwrap();
        assert_eq!(result.as_str().unwrap(), "QUJDRA==");
    }

    #[test]
    fn test_encode_five_bytes() {
        let result = Base64::encode(&[b'A', b'B', b'C', b'D', b'E']).unwrap();
        assert_eq!(result.as_str().unwrap(), "QUJDREU=");
    }

    #[test]
    fn test_encode_six_bytes() {
        let result = Base64::encode(&[b'A', b'B', b'C', b'D', b'E', b'F']).unwrap();
        assert_eq!(result.as_str().unwrap(), "QUJDREVG");
    }

    #[test]
    fn test_encode_hello() {
        let result = Base64::encode(b"hello").unwrap();
        assert_eq!(result.as_str().unwrap(), "aGVsbG8=");
    }

    #[test]
    fn test_decode_empty() {
        let b64 = Base64(vec![]);
        let mut buf = BytesMut::new();
        assert!(b64.decode(&mut buf).is_ok());
        assert!(buf.is_empty());
    }

    #[test]
    fn test_decode_single_byte() {
        let b64 = Base64(b"QQ==".to_vec());
        let mut buf = BytesMut::new();
        b64.decode(&mut buf).unwrap();
        assert_eq!(buf.as_ref(), &[b'A']);
    }

    #[test]
    fn test_decode_two_bytes() {
        let b64 = Base64(b"QUI=".to_vec());
        let mut buf = BytesMut::new();
        b64.decode(&mut buf).unwrap();
        assert_eq!(buf.as_ref(), &[b'A', b'B']);
    }

    #[test]
    fn test_decode_three_bytes() {
        let b64 = Base64(b"QUJD".to_vec());
        let mut buf = BytesMut::new();
        b64.decode(&mut buf).unwrap();
        assert_eq!(buf.as_ref(), &[b'A', b'B', b'C']);
    }

    #[test]
    fn test_decode_hello() {
        let b64 = Base64(b"aGVsbG8=".to_vec());
        let mut buf = BytesMut::new();
        b64.decode(&mut buf).unwrap();
        assert_eq!(buf.as_ref(), b"hello");
    }

    #[test]
    fn test_decode_invalid_char() {
        let b64 = Base64(b"@@@".to_vec());
        let mut buf = BytesMut::new();
        let result = b64.decode(&mut buf);
        assert!(result.is_err());
        match result {
            Err(BytesSerdeError::InvalidBase64Char('@')) => (),
            _ => panic!("Expected InvalidBase64Char error"),
        }
        assert!(buf.is_empty());
    }

    #[test]
    fn test_decode_mixed_valid_invalid() {
        let b64 = Base64(b"QU@I".to_vec());
        let mut buf = BytesMut::new();
        let result = b64.decode(&mut buf);
        assert!(result.is_err());
        assert!(buf.is_empty());
    }

    #[test]
    fn test_decode_padding_only() {
        let b64 = Base64(b"====".to_vec());
        let mut buf = BytesMut::new();
        b64.decode(&mut buf).unwrap();
        assert!(buf.is_empty());
    }

    #[test]
    fn test_decode_no_padding() {
        let b64 = Base64(b"QUJD".to_vec());
        let mut buf = BytesMut::new();
        b64.decode(&mut buf).unwrap();
        assert_eq!(buf.as_ref(), &[b'A', b'B', b'C']);
    }

    #[test]
    fn test_roundtrip_single_byte() {
        for i in 0..=255u8 {
            let original = [i];
            let encoded = Base64::encode(&original).unwrap();

            let mut buf = BytesMut::new();
            encoded.decode(&mut buf).unwrap();
            assert_eq!(buf.as_ref(), &original);
        }
    }

    #[test]
    fn test_roundtrip_multi_byte() {
        let test_cases: &[&[u8]] = &[
            &[1, 2, 3],
            &[255, 254, 253],
            &[0, 1, 2, 3],
            b"hello",
            b"hello world!",
            &[0xFF; 32],
            &[0x00; 32],
        ];

        for &original in test_cases {
            let encoded = Base64::encode(original).unwrap();

            let mut buf = BytesMut::new();
            encoded.decode(&mut buf).unwrap();
            assert_eq!(buf.as_ref(), original);
        }
    }

    #[test]
    fn test_decode_buffer_cleanup_on_error() {
        let mut buf = BytesMut::from("existing_data".as_bytes());
        let original_len = buf.len();

        let b64 = Base64(b"QU@I".to_vec());
        let result = b64.decode(&mut buf);

        assert!(result.is_err());
        assert_eq!(buf.len(), original_len);
    }

    #[test]
    fn test_partial_eq() {
        let b64_1 = Base64::from("hello");
        let b64_2 = Base64::from("hello");
        let b64_3 = Base64::from("world");

        assert_eq!(b64_1, b64_2);
        assert_ne!(b64_1, b64_3);
    }

    #[test]
    fn test_debug() {
        let b64 = Base64::from("hello");
        let debug_str = format!("{:?}", b64);
        assert!(debug_str.contains("Base64"));
    }

    #[test]
    fn test_encode_all_padding_cases() {
        let test_cases: &[(&[u8], &str)] = &[
            (&[0x14], "FA=="),
            (&[0x14, 0xfb], "FPs="),
            (&[0x14, 0xfb, 0x9c], "FPuc"),
        ];

        for &(input, expected) in test_cases {
            let encoded = Base64::encode(input).unwrap();
            assert_eq!(encoded.as_str().unwrap(), expected);
        }
    }

    #[test]
    fn test_decode_with_existing_buffer() {
        let mut buf = BytesMut::from("prefix".as_bytes());
        let b64 = Base64(b"QUI=".to_vec());

        b64.decode(&mut buf).unwrap();
        assert_eq!(buf.as_ref(), b"prefixAB");
    }
}
