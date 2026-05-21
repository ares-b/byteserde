use bytes::{Buf, Bytes, BytesMut};
pub use byteserde_derive::{Deserializer};
use crate::{ByteSerdeResult, BytesSerdeError};

pub trait Deserializer: Sized {
    fn deserialize(buf: &mut BytesMut) -> ByteSerdeResult<Option<Self>>;
}

impl Deserializer for Vec<u8> {
    #[inline(always)]
    fn deserialize(buf: &mut BytesMut) -> ByteSerdeResult<Option<Self>> {
        if buf.len() < 4 {
            return Ok(None);
        }
        let len = u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]) as usize;
        if buf.len() < 4 + len {
            return Ok(None);
        }
        buf.advance(4);
        Ok(Some(buf.split_to(len).to_vec()))
    }
}

impl<const N: usize> Deserializer for [u8; N] {
    #[inline(always)]
    fn deserialize(buf: &mut BytesMut) -> ByteSerdeResult<Option<Self>> {
        if buf.len() < N {
            return Ok(None);
        }
        let mut data = [0u8; N];
        data.copy_from_slice(&buf[..N]);
        buf.advance(N);
        Ok(Some(data))
    }
}

impl Deserializer for String {
    #[inline(always)]
    fn deserialize(buf: &mut BytesMut) -> ByteSerdeResult<Option<Self>> {
        if buf.len() < 4 {
            return Ok(None);
        }
        let data_len = u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]) as usize;
        let total_needed = 4 + data_len;
        if buf.len() < total_needed {
            return Ok(None);
        }
        let s = std::str::from_utf8(&buf[4..total_needed])
            .map_err(BytesSerdeError::Utf8Error)?
            .to_owned();
        buf.advance(total_needed);
        Ok(Some(s))
    }
}

impl Deserializer for u8 {
    #[inline(always)]
    fn deserialize(buf: &mut BytesMut) -> ByteSerdeResult<Option<Self>> {
        if buf.is_empty() {
            return Ok(None);
        }
        let data = buf[0];
        buf.advance(1);
        Ok(Some(data))
    }
}

impl Deserializer for bool {
    #[inline(always)]
    fn deserialize(buf: &mut BytesMut) -> ByteSerdeResult<Option<Self>> {
        match u8::deserialize(buf)? {
            None => Ok(None),
            Some(0) => Ok(Some(false)),
            Some(1) => Ok(Some(true)),
            Some(_) => Err(BytesSerdeError::InvalidData),
        }
    }
}

impl<T: Deserializer> Deserializer for Option<T> {
    #[inline(always)]
    fn deserialize(buf: &mut BytesMut) -> ByteSerdeResult<Option<Self>> {
        match u8::deserialize(buf)? {
            None => Ok(None),
            Some(0) => Ok(Some(None)),
            Some(1) => match T::deserialize(buf)? {
                None => Ok(None),
                Some(v) => Ok(Some(Some(v))),
            },
            Some(_) => Err(BytesSerdeError::InvalidData),
        }
    }
}

impl Deserializer for Bytes {
    #[inline(always)]
    fn deserialize(buf: &mut BytesMut) -> ByteSerdeResult<Option<Self>> {
        if buf.len() < 4 {
            return Ok(None);
        }
        let len = u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]) as usize;
        if buf.len() < 4 + len {
            return Ok(None);
        }
        buf.advance(4);
        Ok(Some(buf.split_to(len).freeze()))
    }
}

impl Deserializer for u16 {
    #[inline(always)]
    fn deserialize(buf: &mut BytesMut) -> ByteSerdeResult<Option<Self>> {
        if buf.len() < 2 {
            return Ok(None);
        }
        Ok(Some(buf.get_u16_le()))
    }
}

impl Deserializer for u32 {
    #[inline(always)]
    fn deserialize(buf: &mut BytesMut) -> ByteSerdeResult<Option<Self>> {
        if buf.len() < 4 {
            return Ok(None);
        }
        Ok(Some(buf.get_u32_le()))
    }
}

impl Deserializer for u64 {
    #[inline(always)]
    fn deserialize(buf: &mut BytesMut) -> ByteSerdeResult<Option<Self>> {
        if buf.len() < 8 {
            return Ok(None);
        }
        Ok(Some(buf.get_u64_le()))
    }
}

impl Deserializer for u128 {
    #[inline(always)]
    fn deserialize(buf: &mut BytesMut) -> ByteSerdeResult<Option<Self>> {
        if buf.len() < 16 {
            return Ok(None);
        }
        Ok(Some(buf.get_u128_le()))
    }
}

impl Deserializer for i8 {
    #[inline(always)]
    fn deserialize(buf: &mut BytesMut) -> ByteSerdeResult<Option<Self>> {
        if buf.is_empty() {
            return Ok(None);
        }
        let data = buf[0] as i8;
        buf.advance(1);
        Ok(Some(data))
    }
}

impl Deserializer for i16 {
    #[inline(always)]
    fn deserialize(buf: &mut BytesMut) -> ByteSerdeResult<Option<Self>> {
        if buf.len() < 2 {
            return Ok(None);
        }
        Ok(Some(buf.get_i16_le()))
    }
}

impl Deserializer for i32 {
    #[inline(always)]
    fn deserialize(buf: &mut BytesMut) -> ByteSerdeResult<Option<Self>> {
        if buf.len() < 4 {
            return Ok(None);
        }
        Ok(Some(buf.get_i32_le()))
    }
}

impl Deserializer for i64 {
    #[inline(always)]
    fn deserialize(buf: &mut BytesMut) -> ByteSerdeResult<Option<Self>> {
        if buf.len() < 8 {
            return Ok(None);
        }
        Ok(Some(buf.get_i64_le()))
    }
}

impl Deserializer for i128 {
    #[inline(always)]
    fn deserialize(buf: &mut BytesMut) -> ByteSerdeResult<Option<Self>> {
        if buf.len() < 16 {
            return Ok(None);
        }
        Ok(Some(buf.get_i128_le()))
    }
}

impl Deserializer for f32 {
    #[inline(always)]
    fn deserialize(buf: &mut BytesMut) -> ByteSerdeResult<Option<Self>> {
        if buf.len() < 4 {
            return Ok(None);
        }
        Ok(Some(buf.get_f32_le()))
    }
}

impl Deserializer for f64 {
    #[inline(always)]
    fn deserialize(buf: &mut BytesMut) -> ByteSerdeResult<Option<Self>> {
        if buf.len() < 8 {
            return Ok(None);
        }
        Ok(Some(buf.get_f64_le()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytes::{BytesMut, BufMut};
    use pretty_assertions::assert_eq;

    #[test]
    fn test_vec_u8_deserialize() {
        let mut buf = BytesMut::new();
        buf.put_u32_le(5);
        buf.put_slice(b"hello");

        let result = Vec::<u8>::deserialize(&mut buf).unwrap().unwrap();
        assert_eq!(result, b"hello");
        assert_eq!(buf.len(), 0);
    }

    #[test]
    fn test_vec_u8_empty() {
        let mut buf = BytesMut::new();
        buf.put_u32_le(0);

        let result = Vec::<u8>::deserialize(&mut buf).unwrap().unwrap();
        assert_eq!(result, Vec::<u8>::new());
    }

    #[test]
    fn test_vec_u8_insufficient_header() {
        let mut buf = BytesMut::new();
        buf.put_slice(&[1, 2]);

        let result = Vec::<u8>::deserialize(&mut buf).unwrap();
        assert!(result.is_none());
        assert_eq!(buf.len(), 2);
    }

    #[test]
    fn test_vec_u8_insufficient_data() {
        let mut buf = BytesMut::new();
        buf.put_u32_le(10);
        buf.put_slice(b"short");

        let before = buf.len();
        let result = Vec::<u8>::deserialize(&mut buf).unwrap();
        assert!(result.is_none());
        assert_eq!(buf.len(), before);
    }

    #[test]
    fn test_byte_array_deserialize() {
        let mut buf = BytesMut::new();
        buf.put_slice(&[1, 2, 3, 4]);

        let result = <[u8; 4]>::deserialize(&mut buf).unwrap().unwrap();
        assert_eq!(result, [1, 2, 3, 4]);
        assert_eq!(buf.len(), 0);
    }

    #[test]
    fn test_byte_array_zero_size() {
        let mut buf = BytesMut::new();

        let result = <[u8; 0]>::deserialize(&mut buf).unwrap().unwrap();
        assert_eq!(result, []);
    }

    #[test]
    fn test_byte_array_insufficient() {
        let mut buf = BytesMut::new();
        buf.put_slice(&[1, 2]);

        let result = <[u8; 4]>::deserialize(&mut buf).unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn test_string_deserialize() {
        let mut buf = BytesMut::new();
        buf.put_u32_le(5);
        buf.put_slice(b"hello");

        let result = String::deserialize(&mut buf).unwrap().unwrap();
        assert_eq!(result, "hello");
        assert_eq!(buf.len(), 0);
    }

    #[test]
    fn test_string_empty() {
        let mut buf = BytesMut::new();
        buf.put_u32_le(0);

        let result = String::deserialize(&mut buf).unwrap().unwrap();
        assert_eq!(result, "");
    }

    #[test]
    fn test_string_insufficient_header() {
        let mut buf = BytesMut::new();
        buf.put_slice(&[1, 2]);

        let result = String::deserialize(&mut buf).unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn test_string_insufficient_data() {
        let mut buf = BytesMut::new();
        buf.put_u32_le(10);
        buf.put_slice(b"short");

        let result = String::deserialize(&mut buf).unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn test_string_invalid_utf8() {
        let mut buf = BytesMut::new();
        buf.put_u32_le(4);
        buf.put_slice(&[0xFF, 0xFE, 0xFD, 0xFC]);

        let result = String::deserialize(&mut buf);
        assert!(result.is_err());
    }

    #[test]
    fn test_u8() {
        let mut buf = BytesMut::new();
        buf.put_u8(42);

        let result = u8::deserialize(&mut buf).unwrap().unwrap();
        assert_eq!(result, 42);
        assert_eq!(buf.len(), 0);
    }

    #[test]
    fn test_u8_insufficient() {
        let mut buf = BytesMut::new();

        let result = u8::deserialize(&mut buf).unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn test_bool_true() {
        let mut buf = BytesMut::new();
        buf.put_u8(1);

        let result = bool::deserialize(&mut buf).unwrap().unwrap();
        assert_eq!(result, true);
    }

    #[test]
    fn test_bool_false() {
        let mut buf = BytesMut::new();
        buf.put_u8(0);

        let result = bool::deserialize(&mut buf).unwrap().unwrap();
        assert_eq!(result, false);
    }

    #[test]
    fn test_bool_non_zero() {
        let mut buf = BytesMut::new();
        buf.put_u8(255);

        let result = bool::deserialize(&mut buf);
        assert!(result.is_err());
    }

    #[test]
    fn test_u16() {
        let mut buf = BytesMut::new();
        buf.put_u16_le(0x1234);

        let result = u16::deserialize(&mut buf).unwrap().unwrap();
        assert_eq!(result, 0x1234);
        assert_eq!(buf.len(), 0);
    }

    #[test]
    fn test_u16_insufficient() {
        let mut buf = BytesMut::new();
        buf.put_u8(1);

        let result = u16::deserialize(&mut buf).unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn test_u32() {
        let mut buf = BytesMut::new();
        buf.put_u32_le(0x12345678);

        let result = u32::deserialize(&mut buf).unwrap().unwrap();
        assert_eq!(result, 0x12345678);
        assert_eq!(buf.len(), 0);
    }

    #[test]
    fn test_u32_insufficient() {
        let mut buf = BytesMut::new();
        buf.put_slice(&[1, 2, 3]);

        let result = u32::deserialize(&mut buf).unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn test_u64() {
        let mut buf = BytesMut::new();
        buf.put_u64_le(0x123456789ABCDEF0);

        let result = u64::deserialize(&mut buf).unwrap().unwrap();
        assert_eq!(result, 0x123456789ABCDEF0);
        assert_eq!(buf.len(), 0);
    }

    #[test]
    fn test_u64_insufficient() {
        let mut buf = BytesMut::new();
        buf.put_slice(&[1; 7]);

        let result = u64::deserialize(&mut buf).unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn test_u128() {
        let mut buf = BytesMut::new();
        buf.put_u128_le(0x123456789ABCDEF0FEDCBA9876543210);

        let result = u128::deserialize(&mut buf).unwrap().unwrap();
        assert_eq!(result, 0x123456789ABCDEF0FEDCBA9876543210);
        assert_eq!(buf.len(), 0);
    }

    #[test]
    fn test_u128_insufficient() {
        let mut buf = BytesMut::new();
        buf.put_slice(&[1; 15]);

        let result = u128::deserialize(&mut buf).unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn test_i8() {
        let mut buf = BytesMut::new();
        buf.put_i8(-42);

        let result = i8::deserialize(&mut buf).unwrap().unwrap();
        assert_eq!(result, -42);
        assert_eq!(buf.len(), 0);
    }

    #[test]
    fn test_i8_insufficient() {
        let mut buf = BytesMut::new();

        let result = i8::deserialize(&mut buf).unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn test_i16() {
        let mut buf = BytesMut::new();
        buf.put_i16_le(-12345);

        let result = i16::deserialize(&mut buf).unwrap().unwrap();
        assert_eq!(result, -12345);
        assert_eq!(buf.len(), 0);
    }

    #[test]
    fn test_i16_insufficient() {
        let mut buf = BytesMut::new();
        buf.put_u8(1);

        let result = i16::deserialize(&mut buf).unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn test_i32() {
        let mut buf = BytesMut::new();
        buf.put_i32_le(-123456789);

        let result = i32::deserialize(&mut buf).unwrap().unwrap();
        assert_eq!(result, -123456789);
        assert_eq!(buf.len(), 0);
    }

    #[test]
    fn test_i32_insufficient() {
        let mut buf = BytesMut::new();
        buf.put_slice(&[1, 2, 3]);

        let result = i32::deserialize(&mut buf).unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn test_i64() {
        let mut buf = BytesMut::new();
        buf.put_i64_le(-1234567890123456789);

        let result = i64::deserialize(&mut buf).unwrap().unwrap();
        assert_eq!(result, -1234567890123456789);
        assert_eq!(buf.len(), 0);
    }

    #[test]
    fn test_i64_insufficient() {
        let mut buf = BytesMut::new();
        buf.put_slice(&[1; 7]);

        let result = i64::deserialize(&mut buf).unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn test_i128() {
        let mut buf = BytesMut::new();
        buf.put_i128_le(-12345678901234567890123456789012345);

        let result = i128::deserialize(&mut buf).unwrap().unwrap();
        assert_eq!(result, -12345678901234567890123456789012345);
        assert_eq!(buf.len(), 0);
    }

    #[test]
    fn test_i128_insufficient() {
        let mut buf = BytesMut::new();
        buf.put_slice(&[1; 15]);

        let result = i128::deserialize(&mut buf).unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn test_f32() {
        let mut buf = BytesMut::new();
        buf.put_f32_le(3.14159);

        let result = f32::deserialize(&mut buf).unwrap().unwrap();
        assert!((result - 3.14159).abs() < f32::EPSILON);
        assert_eq!(buf.len(), 0);
    }

    #[test]
    fn test_f32_nan() {
        let mut buf = BytesMut::new();
        buf.put_f32_le(f32::NAN);

        let result = f32::deserialize(&mut buf).unwrap().unwrap();
        assert!(result.is_nan());
    }

    #[test]
    fn test_f32_infinity() {
        let mut buf = BytesMut::new();
        buf.put_f32_le(f32::INFINITY);

        let result = f32::deserialize(&mut buf).unwrap().unwrap();
        assert_eq!(result, f32::INFINITY);
    }

    #[test]
    fn test_f32_insufficient() {
        let mut buf = BytesMut::new();
        buf.put_slice(&[1, 2, 3]);

        let result = f32::deserialize(&mut buf).unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn test_f64() {
        let mut buf = BytesMut::new();
        buf.put_f64_le(3.141592653589793);

        let result = f64::deserialize(&mut buf).unwrap().unwrap();
        assert!((result - 3.141592653589793).abs() < f64::EPSILON);
        assert_eq!(buf.len(), 0);
    }

    #[test]
    fn test_f64_nan() {
        let mut buf = BytesMut::new();
        buf.put_f64_le(f64::NAN);

        let result = f64::deserialize(&mut buf).unwrap().unwrap();
        assert!(result.is_nan());
    }

    #[test]
    fn test_f64_infinity() {
        let mut buf = BytesMut::new();
        buf.put_f64_le(f64::INFINITY);

        let result = f64::deserialize(&mut buf).unwrap().unwrap();
        assert_eq!(result, f64::INFINITY);
    }

    #[test]
    fn test_f64_insufficient() {
        let mut buf = BytesMut::new();
        buf.put_slice(&[1; 7]);

        let result = f64::deserialize(&mut buf).unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn test_multiple_deserializations() {
        let mut buf = BytesMut::new();
        buf.put_u32_le(42);
        buf.put_u8(1);
        buf.put_u32_le(4);
        buf.put_slice(b"test");

        assert_eq!(u32::deserialize(&mut buf).unwrap().unwrap(), 42);
        assert_eq!(bool::deserialize(&mut buf).unwrap().unwrap(), true);
        assert_eq!(String::deserialize(&mut buf).unwrap().unwrap(), "test");
        assert_eq!(buf.len(), 0);
    }
}
