use std::fmt;
use bytes::{BytesMut, BufMut};
use crate::{constants, BytesSerdeError};
use super::{ByteSerdeResult, Encoder, Decoder};

#[derive(PartialEq, Debug)]
pub struct Base58(pub Vec<u8>);

impl Base58 {
    pub fn as_str(&self) -> Result<&str, BytesSerdeError> {
        str::from_utf8(&self.0).map_err(BytesSerdeError::Utf8Error)
    }
}

impl From<&str> for Base58 {
    fn from(s: &str) -> Self {
        Base58(s.as_bytes().to_vec())
    }
}

impl From<String> for Base58 {
    fn from(s: String) -> Self {
        Base58(s.into_bytes())
    }
}

impl From<Vec<u8>> for Base58 {
    fn from(v: Vec<u8>) -> Self {
        Base58(v)
    }
}

impl From<&[u8]> for Base58 {
    fn from(s: &[u8]) -> Self {
        Base58(s.to_vec())
    }
}

impl fmt::Display for Base58 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.as_str() {
            Ok(s) => write!(f, "{}", s),
            Err(_) => write!(f, "<invalid utf-8>"),
        }
    }
}

impl Encoder for Base58 {
    #[inline(always)]
    fn encode(bytes: &[u8]) -> Option<Self> {
        if bytes.is_empty() {
            return None;
        }

        let zeros = bytes.iter().take_while(|&&b| b == 0).count();
        let max_len = bytes.len().saturating_mul(137) / 100 + 1;
        let mut number: Vec<u8> = Vec::with_capacity(max_len);

        for &byte in bytes.iter().skip(zeros) {
            let mut carry = byte as u32;
            for num in &mut number {
                let result = (*num as u64) * 256 + carry as u64;
                *num = (result % 58) as u8;
                carry = (result / 58) as u32;
            }
            while carry > 0 {
                number.push((carry % 58) as u8);
                carry /= 58;
            }
        }

        let mut result = Vec::with_capacity(zeros + number.len());
        result.extend(std::iter::repeat(b'1').take(zeros));
        for i in (0..number.len()).rev() {
            result.push(constants::BASE58_LOOKUP_TABLE[number[i] as usize]);
        }

        Some(Base58(result))
    }
}

impl Decoder for Base58 {
    fn decode(&self, buf: &mut BytesMut) -> ByteSerdeResult<()> {
        let encoded = &self.0;
        let zeros = encoded.iter().take_while(|&&b| b == b'1').count();
        let non_zero = &encoded[zeros..];
        let start_len = buf.len();

        if non_zero.is_empty() {
            buf.reserve(zeros);
            for _ in 0..zeros {
                buf.put_u8(0);
            }
            return Ok(());
        }

        let lookup = &constants::BASE58_REVERSE_LOOKUP_TABLE;
        let mut number: Vec<u8> = Vec::new();

        for &byte in non_zero {
            let value = lookup[byte as usize];
            if value == u8::MAX {
                buf.truncate(start_len);
                return Err(BytesSerdeError::InvalidBase58Char(byte as char));
            }

            let mut carry = value as u32;
            for n in &mut number {
                carry += (*n as u32) * 58;
                *n = (carry & 0xFF) as u8;
                carry >>= 8;
            }
            if carry > 0 {
                number.push(carry as u8);
            }
        }

        buf.reserve(zeros + number.len());
        for _ in 0..zeros {
            buf.put_u8(0);
        }
        for i in (0..number.len()).rev() {
            buf.put_u8(number[i]);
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
        let b58 = Base58::from("hello");
        assert_eq!(b58.0, b"hello");
    }

    #[test]
    fn test_from_string() {
        let b58 = Base58::from("hello".to_string());
        assert_eq!(b58.0, b"hello");
    }

    #[test]
    fn test_from_vec_u8() {
        let b58 = Base58::from(vec![1u8, 2, 3]);
        assert_eq!(b58.0, &[1, 2, 3]);
    }

    #[test]
    fn test_from_slice_u8() {
        let b58 = Base58::from(&[1u8, 2, 3][..]);
        assert_eq!(b58.0, &[1, 2, 3]);
    }

    #[test]
    fn test_as_str_valid() {
        let b58 = Base58::from("hello");
        assert_eq!(b58.as_str().unwrap(), "hello");
    }

    #[test]
    fn test_as_str_invalid_utf8() {
        let b58 = Base58(vec![0xFF, 0xFE]);
        assert!(b58.as_str().is_err());
    }

    #[test]
    fn test_display_valid() {
        let b58 = Base58::from("hello");
        assert_eq!(format!("{}", b58), "hello");
    }

    #[test]
    fn test_display_invalid_utf8() {
        let b58 = Base58(vec![0xFF, 0xFE]);
        assert_eq!(format!("{}", b58), "<invalid utf-8>");
    }

    #[test]
    fn test_encode_empty() {
        assert!(Base58::encode(&[]).is_none());
    }

    #[test]
    fn test_encode_single_zero() {
        let result = Base58::encode(&[0u8]).unwrap();
        assert_eq!(result.0, b"1");
    }

    #[test]
    fn test_encode_multiple_zeros() {
        let result = Base58::encode(&[0u8, 0, 0]).unwrap();
        assert_eq!(result.0, b"111");
    }

    #[test]
    fn test_encode_leading_zeros() {
        let result = Base58::encode(&[0u8, 0, 1]).unwrap();
        assert_eq!(result.as_str().unwrap(), "112");
    }

    #[test]
    fn test_encode_simple() {
        let result = Base58::encode(&[1u8]).unwrap();
        assert_eq!(result.as_str().unwrap(), "2");
    }

    #[test]
    fn test_encode_hello() {
        let result = Base58::encode(b"hello").unwrap();
        assert!(result.as_str().is_ok());
    }

    #[test]
    fn test_decode_empty() {
        let b58 = Base58(vec![]);
        let mut buf = BytesMut::new();
        assert!(b58.decode(&mut buf).is_ok());
        assert!(buf.is_empty());
    }

    #[test]
    fn test_decode_single_zero() {
        let b58 = Base58(b"1".to_vec());
        let mut buf = BytesMut::new();
        b58.decode(&mut buf).unwrap();
        assert_eq!(buf.as_ref(), &[0u8]);
    }

    #[test]
    fn test_decode_multiple_zeros() {
        let b58 = Base58(b"111".to_vec());
        let mut buf = BytesMut::new();
        b58.decode(&mut buf).unwrap();
        assert_eq!(buf.as_ref(), &[0u8, 0, 0]);
    }

    #[test]
    fn test_decode_leading_zeros() {
        let b58 = Base58(b"112".to_vec());
        let mut buf = BytesMut::new();
        b58.decode(&mut buf).unwrap();
        assert_eq!(buf.as_ref(), &[0u8, 0, 1]);
    }

    #[test]
    fn test_decode_simple() {
        let b58 = Base58(b"2".to_vec());
        let mut buf = BytesMut::new();
        b58.decode(&mut buf).unwrap();
        assert_eq!(buf.as_ref(), &[1u8]);
    }

    #[test]
    fn test_decode_invalid_char() {
        let b58 = Base58(b"0".to_vec());
        let mut buf = BytesMut::new();
        let result = b58.decode(&mut buf);
        assert!(result.is_err());
        match result {
            Err(BytesSerdeError::InvalidBase58Char('0')) => (),
            _ => panic!("Expected InvalidBase58Char error"),
        }
        assert!(buf.is_empty());
    }

    #[test]
    fn test_decode_invalid_chars() {
        let invalid_chars = ['0', 'O', 'I', 'l'];
        for &ch in &invalid_chars {
            let b58 = Base58(vec![ch as u8]);
            let mut buf = BytesMut::new();
            let result = b58.decode(&mut buf);
            assert!(result.is_err());
            assert!(buf.is_empty());
        }
    }

    #[test]
    fn test_roundtrip_zeros() {
        let original = &[0u8, 0, 0];
        let encoded = Base58::encode(original).unwrap();

        let mut buf = BytesMut::new();
        encoded.decode(&mut buf).unwrap();
        assert_eq!(buf.as_ref(), original);
    }

    #[test]
    fn test_roundtrip_single_byte() {
        for i in 1..=255u8 {
            let original = [i];
            let encoded = Base58::encode(&original).unwrap();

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
            &[0xFF; 32],
            &[0xFF; 200],
        ];

        for &original in test_cases {
            let encoded = Base58::encode(original).unwrap();

            let mut buf = BytesMut::new();
            encoded.decode(&mut buf).unwrap();
            assert_eq!(buf.as_ref(), original);
        }
    }

    #[test]
    fn test_decode_buffer_cleanup_on_error() {
        let mut buf = BytesMut::from("existing_data".as_bytes());
        let original_len = buf.len();

        let b58 = Base58(b"0invalid".to_vec());
        let result = b58.decode(&mut buf);

        assert!(result.is_err());
        assert_eq!(buf.len(), original_len);
    }

    #[test]
    fn test_partial_eq() {
        let b58_1 = Base58::from("hello");
        let b58_2 = Base58::from("hello");
        let b58_3 = Base58::from("world");

        assert_eq!(b58_1, b58_2);
        assert_ne!(b58_1, b58_3);
    }

    #[test]
    fn test_debug() {
        let b58 = Base58::from("hello");
        let debug_str = format!("{:?}", b58);
        assert!(debug_str.contains("Base58"));
    }
}
