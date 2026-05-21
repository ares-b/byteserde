use bytes::{BufMut, Bytes, BytesMut};
use crate::ByteSerdeResult;
pub use byteserde_derive::{Serializer};

pub trait Serializer {
    fn serialize(&self, buf: &mut BytesMut) -> ByteSerdeResult<()>;
}

impl Serializer for &[u8] {
    #[inline]
    fn serialize(&self, buf: &mut BytesMut) -> ByteSerdeResult<()> {
        let len = u32::try_from(self.len()).map_err(|_| crate::BytesSerdeError::InvalidData)?;
        buf.reserve(4 + self.len());
        buf.put_u32_le(len);
        buf.put_slice(self);
        Ok(())
    }
}

impl<const N: usize> Serializer for [u8; N] {
    #[inline]
    fn serialize(&self, buf: &mut BytesMut) -> ByteSerdeResult<()> {
        buf.extend_from_slice(self);
        Ok(())
    }
}
impl Serializer for Vec<u8> {
    #[inline]
    fn serialize(&self, buf: &mut BytesMut) -> ByteSerdeResult<()> {
        self.as_slice().serialize(buf)
    }
}

impl Serializer for &str {
    #[inline(always)]
    fn serialize(&self, buf: &mut BytesMut) -> ByteSerdeResult<()> {
        self.as_bytes().serialize(buf)
    }
}

impl Serializer for String {
    #[inline(always)]
    fn serialize(&self, buf: &mut BytesMut) -> ByteSerdeResult<()>{
        self.as_str().serialize(buf)
    }
}

impl Serializer for bool {
    #[inline(always)]
    fn serialize(&self, buf: &mut BytesMut) -> ByteSerdeResult<()>{
        buf.put_u8(if *self { 1 } else { 0 });
        Ok(())
    }
}

impl<T: Serializer> Serializer for Option<T> {
    #[inline(always)]
    fn serialize(&self, buf: &mut BytesMut) -> ByteSerdeResult<()> {
        match self {
            None => buf.put_u8(0),
            Some(v) => {
                buf.put_u8(1);
                v.serialize(buf)?;
            }
        }
        Ok(())
    }
}

impl Serializer for bytes::Bytes {
    #[inline(always)]
    fn serialize(&self, buf: &mut BytesMut) -> ByteSerdeResult<()> {
        self.as_ref().serialize(buf)
    }
}

impl Serializer for u8 {
    #[inline(always)]
    fn serialize(&self, buf: &mut BytesMut) -> ByteSerdeResult<()>{
        buf.put_u8(*self);
        Ok(())
    }
}

impl Serializer for u16 {
    #[inline(always)]
    fn serialize(&self, buf: &mut BytesMut) -> ByteSerdeResult<()>{
        buf.put_u16_le(*self);
        Ok(())
    }
}

impl Serializer for u32 {
    #[inline(always)]
    fn serialize(&self, buf: &mut BytesMut) -> ByteSerdeResult<()>{
        buf.put_u32_le(*self);
        Ok(())
    }
}

impl Serializer for u64 {
    #[inline(always)]
    fn serialize(&self, buf: &mut BytesMut) -> ByteSerdeResult<()>{
        buf.put_u64_le(*self);
        Ok(())
    }
}

impl Serializer for u128 {
    #[inline(always)]
    fn serialize(&self, buf: &mut BytesMut) -> ByteSerdeResult<()>{
        buf.put_u128_le(*self);
        Ok(())
    }
}

impl Serializer for i8 {
    #[inline(always)]
    fn serialize(&self, buf: &mut BytesMut) -> ByteSerdeResult<()>{
        buf.put_i8(*self);
        Ok(())
    }
}

impl Serializer for i16 {
    #[inline(always)]
    fn serialize(&self, buf: &mut BytesMut) -> ByteSerdeResult<()>{
        buf.put_i16_le(*self);
        Ok(())
    }
}

impl Serializer for i32 {
    #[inline(always)]
    fn serialize(&self, buf: &mut BytesMut) -> ByteSerdeResult<()>{
        buf.put_i32_le(*self);
        Ok(())
    }
}

impl Serializer for i64 {
    #[inline(always)]
    fn serialize(&self, buf: &mut BytesMut) -> ByteSerdeResult<()>{
        buf.put_i64_le(*self);
        Ok(())
    }
}

impl Serializer for i128 {
    #[inline(always)]
    fn serialize(&self, buf: &mut BytesMut) -> ByteSerdeResult<()>{
        buf.put_i128_le(*self);
        Ok(())
    }
}

impl Serializer for f32 {
    #[inline(always)]
    fn serialize(&self, buf: &mut BytesMut) -> ByteSerdeResult<()>{
        buf.put_f32_le(*self);
        Ok(())
    }
}

impl Serializer for f64 {
    #[inline(always)]
    fn serialize(&self, buf: &mut BytesMut) -> ByteSerdeResult<()>{
        buf.put_f64_le(*self);
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use bytes::BytesMut;
    use pretty_assertions::assert_eq;
    
    #[test]
    fn test_byte_slice_serialization() {
        let mut buf = BytesMut::new();
        let data = b"hello";
        
        data.as_slice().serialize(&mut buf).unwrap();
        
        assert_eq!(buf[0..4], [5, 0, 0, 0]);
        assert_eq!(buf[4..9], *b"hello");
        assert_eq!(buf.len(), 9);
    }

    #[test]
    fn test_empty_byte_slice() {
        let mut buf = BytesMut::new();
        let data: &[u8] = &[];
        
        data.serialize(&mut buf).unwrap();
        
        assert_eq!(buf[0..4], [0, 0, 0, 0]);
        assert_eq!(buf.len(), 4);
    }

    #[test]
    fn test_large_byte_slice() {
        let mut buf = BytesMut::new();
        let data = vec![0xAB; 65536];
        
        data.as_slice().serialize(&mut buf).unwrap();
        
        assert_eq!(buf[0..4], [0, 0, 1, 0]);
        assert_eq!(buf.len(), 65540);
        assert!(buf[4..].iter().all(|&b| b == 0xAB));
    }

    #[test]
    fn test_byte_array_serialization() {
        let mut buf = BytesMut::new();
        let data: [u8; 4] = [0xDE, 0xAD, 0xBE, 0xEF];
        
        data.serialize(&mut buf).unwrap();
        
        assert_eq!(buf.as_ref(), &[0xDE, 0xAD, 0xBE, 0xEF]);
        assert_eq!(buf.len(), 4);
    }

    #[test]
    fn test_empty_byte_array() {
        let mut buf = BytesMut::new();
        let data: [u8; 0] = [];
        
        data.serialize(&mut buf).unwrap();
        
        assert_eq!(buf.len(), 0);
    }

    #[test]
    fn test_vec_serialization() {
        let mut buf = BytesMut::new();
        let data = vec![1, 2, 3, 4, 5];
        
        data.serialize(&mut buf).unwrap();
        
        assert_eq!(buf[0..4], [5, 0, 0, 0]);
        assert_eq!(buf[4..9], [1, 2, 3, 4, 5]);
        assert_eq!(buf.len(), 9);
    }

    #[test]
    fn test_empty_vec() {
        let mut buf = BytesMut::new();
        let data: Vec<u8> = Vec::new();
        
        data.serialize(&mut buf).unwrap();
        
        assert_eq!(buf[0..4], [0, 0, 0, 0]);
        assert_eq!(buf.len(), 4);
    }

    #[test]
    fn test_str_serialization() {
        let mut buf = BytesMut::new();
        let data = "test";
        
        data.serialize(&mut buf).unwrap();
        
        assert_eq!(buf[0..4], [4, 0, 0, 0]);
        assert_eq!(buf[4..8], *b"test");
        assert_eq!(buf.len(), 8);
    }

    #[test]
    fn test_empty_str() {
        let mut buf = BytesMut::new();
        let data = "";
        
        data.serialize(&mut buf).unwrap();
        
        assert_eq!(buf[0..4], [0, 0, 0, 0]);
        assert_eq!(buf.len(), 4);
    }

    #[test]
    fn test_unicode_str() {
        let mut buf = BytesMut::new();
        let data = "café";
        
        data.serialize(&mut buf).unwrap();
        
        assert_eq!(buf[0..4], [5, 0, 0, 0]);
        assert_eq!(&buf[4..9], "café".as_bytes());
        assert_eq!(buf.len(), 9);
    }

    #[test]
    fn test_string_serialization() {
        let mut buf = BytesMut::new();
        let data = String::from("hello world");
        
        data.serialize(&mut buf).unwrap();
        
        assert_eq!(buf[0..4], [11, 0, 0, 0]);
        assert_eq!(buf[4..15], *b"hello world");
        assert_eq!(buf.len(), 15);
    }

    #[test]
    fn test_empty_string() {
        let mut buf = BytesMut::new();
        let data = String::new();
        
        data.serialize(&mut buf).unwrap();
        
        assert_eq!(buf[0..4], [0, 0, 0, 0]);
        assert_eq!(buf.len(), 4);
    }

    #[test]
    fn test_bool_true() {
        let mut buf = BytesMut::new();
        true.serialize(&mut buf).unwrap();
        
        assert_eq!(buf.as_ref(), &[1]);
        assert_eq!(buf.len(), 1);
    }

    #[test]
    fn test_bool_false() {
        let mut buf = BytesMut::new();
        false.serialize(&mut buf).unwrap();
        
        assert_eq!(buf.as_ref(), &[0]);
        assert_eq!(buf.len(), 1);
    }

    #[test]
    fn test_u8_values() {
        let test_cases = [0u8, 1, 127, 128, 255];
        
        for &value in &test_cases {
            let mut buf = BytesMut::new();
            value.serialize(&mut buf).unwrap();
            
            assert_eq!(buf.as_ref(), &[value]);
            assert_eq!(buf.len(), 1);
        }
    }

    #[test]
    fn test_u16_values() {
        let test_cases = [0u16, 1, 255, 256, 32767, 32768, 65535];
        
        for &value in &test_cases {
            let mut buf = BytesMut::new();
            value.serialize(&mut buf).unwrap();
            
            let expected = value.to_le_bytes();
            assert_eq!(buf.as_ref(), &expected);
            assert_eq!(buf.len(), 2);
        }
    }

    #[test]
    fn test_u32_values() {
        let test_cases = [0u32, 1, 255, 65536, 2147483647, 2147483648, 4294967295];
        
        for &value in &test_cases {
            let mut buf = BytesMut::new();
            value.serialize(&mut buf).unwrap();
            
            let expected = value.to_le_bytes();
            assert_eq!(buf.as_ref(), &expected);
            assert_eq!(buf.len(), 4);
        }
    }

    #[test]
    fn test_u64_values() {
        let test_cases = [
            0u64, 
            1, 
            4294967296, 
            9223372036854775807, 
            9223372036854775808, 
            18446744073709551615
        ];
        
        for &value in &test_cases {
            let mut buf = BytesMut::new();
            value.serialize(&mut buf).unwrap();
            
            let expected = value.to_le_bytes();
            assert_eq!(buf.as_ref(), &expected);
            assert_eq!(buf.len(), 8);
        }
    }

    #[test]
    fn test_u128_values() {
        let test_cases = [
            0u128,
            1,
            18446744073709551616,
            u128::MAX
        ];
        
        for &value in &test_cases {
            let mut buf = BytesMut::new();
            value.serialize(&mut buf).unwrap();
            
            let expected = value.to_le_bytes();
            assert_eq!(buf.as_ref(), &expected);
            assert_eq!(buf.len(), 16);
        }
    }

    #[test]
    fn test_i8_values() {
        let test_cases = [-128i8, -1, 0, 1, 127];
        
        for &value in &test_cases {
            let mut buf = BytesMut::new();
            value.serialize(&mut buf).unwrap();
            
            let expected = value.to_le_bytes();
            assert_eq!(buf.as_ref(), &expected);
            assert_eq!(buf.len(), 1);
        }
    }

    #[test]
    fn test_i16_values() {
        let test_cases = [-32768i16, -1, 0, 1, 32767];
        
        for &value in &test_cases {
            let mut buf = BytesMut::new();
            value.serialize(&mut buf).unwrap();
            
            let expected = value.to_le_bytes();
            assert_eq!(buf.as_ref(), &expected);
            assert_eq!(buf.len(), 2);
        }
    }

    #[test]
    fn test_i32_values() {
        let test_cases = [-2147483648i32, -1, 0, 1, 2147483647];
        
        for &value in &test_cases {
            let mut buf = BytesMut::new();
            value.serialize(&mut buf).unwrap();
            
            let expected = value.to_le_bytes();
            assert_eq!(buf.as_ref(), &expected);
            assert_eq!(buf.len(), 4);
        }
    }

    #[test]
    fn test_i64_values() {
        let test_cases = [-9223372036854775808i64, -1, 0, 1, 9223372036854775807];
        
        for &value in &test_cases {
            let mut buf = BytesMut::new();
            value.serialize(&mut buf).unwrap();
            
            let expected = value.to_le_bytes();
            assert_eq!(buf.as_ref(), &expected);
            assert_eq!(buf.len(), 8);
        }
    }

    #[test]
    fn test_i128_values() {
        let test_cases = [i128::MIN, -1i128, 0, 1, i128::MAX];
        
        for &value in &test_cases {
            let mut buf = BytesMut::new();
            value.serialize(&mut buf).unwrap();
            
            let expected = value.to_le_bytes();
            assert_eq!(buf.as_ref(), &expected);
            assert_eq!(buf.len(), 16);
        }
    }

    #[test]
    fn test_f32_values() {
        let test_cases = [
            0.0f32,
            -0.0,
            1.0,
            -1.0,
            f32::MIN,
            f32::MAX,
            f32::MIN_POSITIVE,
            f32::INFINITY,
            f32::NEG_INFINITY,
        ];
        
        for &value in &test_cases {
            let mut buf = BytesMut::new();
            value.serialize(&mut buf).unwrap();
            
            let expected = value.to_le_bytes();
            assert_eq!(buf.as_ref(), &expected);
            assert_eq!(buf.len(), 4);
        }
    }

    #[test]
    fn test_f32_nan() {
        let mut buf = BytesMut::new();
        f32::NAN.serialize(&mut buf).unwrap();
        
        assert_eq!(buf.len(), 4);
        
        let reconstructed = f32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]);
        assert!(reconstructed.is_nan());
    }

    #[test]
    fn test_f64_values() {
        let test_cases = [
            0.0f64,
            -0.0,
            1.0,
            -1.0,
            f64::MIN,
            f64::MAX,
            f64::MIN_POSITIVE,
            f64::INFINITY,
            f64::NEG_INFINITY,
        ];
        
        for &value in &test_cases {
            let mut buf = BytesMut::new();
            value.serialize(&mut buf).unwrap();
            
            let expected = value.to_le_bytes();
            assert_eq!(buf.as_ref(), &expected);
            assert_eq!(buf.len(), 8);
        }
    }

    #[test]
    fn test_f64_nan() {
        let mut buf = BytesMut::new();
        f64::NAN.serialize(&mut buf).unwrap();
        
        assert_eq!(buf.len(), 8);
        
        let bytes: [u8; 8] = buf[0..8].try_into().unwrap();
        let reconstructed = f64::from_le_bytes(bytes);
        assert!(reconstructed.is_nan());
    }

    #[test]
    fn test_multiple_serializations() {
        let mut buf = BytesMut::new();
        
        42u32.serialize(&mut buf).unwrap();
        true.serialize(&mut buf).unwrap();
        "test".serialize(&mut buf).unwrap();
        
        let expected = [
            42, 0, 0, 0,
            1,
            4, 0, 0, 0, b't', b'e', b's', b't'
        ];
        
        assert_eq!(buf.as_ref(), &expected);
        assert_eq!(buf.len(), 13);
    }

    #[test]
    fn test_buffer_growth() {
        let mut buf = BytesMut::with_capacity(1);
        let large_data = vec![0xAB; 1000];
        
        large_data.serialize(&mut buf).unwrap();
        
        assert_eq!(buf.len(), 1004);
        assert_eq!(buf[0..4], [232, 3, 0, 0]);
        assert!(buf[4..].iter().all(|&b| b == 0xAB));
    }

    #[test]
    fn test_reserved_capacity() {
        let mut buf = BytesMut::new();
        let data = vec![1, 2, 3];
        
        data.as_slice().serialize(&mut buf).unwrap();
        
        assert_eq!(buf.len(), 7);
    }
}
