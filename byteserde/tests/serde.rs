#[cfg(test)]
mod tests {
    use byteserde::{Serializer, Deserializer};
    use bytes::BytesMut;
    use pretty_assertions::assert_eq;

    fn test_roundtrip<T: Serializer + Deserializer + PartialEq + std::fmt::Debug>(value: T) {
        let mut buf = BytesMut::new();
        value.serialize(&mut buf).unwrap();
        let decoded = T::deserialize(&mut buf).unwrap().unwrap();
        assert_eq!(value, decoded);
    }

    #[test]
    fn test_u8_roundtrip() {
        test_roundtrip(0u8);
        test_roundtrip(255u8);
    }

    #[test]
    fn test_u16_roundtrip() {
        test_roundtrip(0u16);
        test_roundtrip(65535u16);
    }

    #[test]
    fn test_u32_roundtrip() {
        test_roundtrip(0u32);
        test_roundtrip(u32::MAX);
    }

    #[test]
    fn test_u64_roundtrip() {
        test_roundtrip(0u64);
        test_roundtrip(u64::MAX);
    }

    #[test]
    fn test_u128_roundtrip() {
        test_roundtrip(0u128);
        test_roundtrip(u128::MAX);
    }

    #[test]
    fn test_i8_roundtrip() {
        test_roundtrip(i8::MIN);
        test_roundtrip(0i8);
        test_roundtrip(i8::MAX);
    }

    #[test]
    fn test_i16_roundtrip() {
        test_roundtrip(i16::MIN);
        test_roundtrip(0i16);
        test_roundtrip(i16::MAX);
    }

    #[test]
    fn test_i32_roundtrip() {
        test_roundtrip(i32::MIN);
        test_roundtrip(0i32);
        test_roundtrip(i32::MAX);
    }

    #[test]
    fn test_i64_roundtrip() {
        test_roundtrip(i64::MIN);
        test_roundtrip(0i64);
        test_roundtrip(i64::MAX);
    }

    #[test]
    fn test_i128_roundtrip() {
        test_roundtrip(i128::MIN);
        test_roundtrip(0i128);
        test_roundtrip(i128::MAX);
    }

    #[test]
    fn test_f32_roundtrip() {
        test_roundtrip(0.0f32);
        test_roundtrip(3.14159f32);
        test_roundtrip(f32::MIN);
        test_roundtrip(f32::MAX);
        test_roundtrip(f32::INFINITY);
        test_roundtrip(f32::NEG_INFINITY);
    }

    #[test]
    fn test_f64_roundtrip() {
        test_roundtrip(0.0f64);
        test_roundtrip(3.141592653589793f64);
        test_roundtrip(f64::MIN);
        test_roundtrip(f64::MAX);
        test_roundtrip(f64::INFINITY);
        test_roundtrip(f64::NEG_INFINITY);
    }

    #[test]
    fn test_bool_roundtrip() {
        test_roundtrip(true);
        test_roundtrip(false);
    }

    #[test]
    fn test_string_roundtrip() {
        test_roundtrip("".to_string());
        test_roundtrip("hello".to_string());
        test_roundtrip("café".to_string());
        test_roundtrip("🚀".to_string());
    }

    #[test]
    fn test_vec_roundtrip() {
        test_roundtrip(vec![]);
        test_roundtrip(vec![1, 2, 3]);
        test_roundtrip(vec![255u8; 100]);
    }

    #[test]
    fn test_byte_array_roundtrip() {
        let mut buf = BytesMut::new();
        let array = [1u8, 2, 3, 4];

        array.serialize(&mut buf).unwrap();
        let decoded = <[u8; 4]>::deserialize(&mut buf).unwrap().unwrap();
        assert_eq!(array, decoded);
    }

    #[test]
    fn test_str_roundtrip() {
        let mut buf = BytesMut::new();
        let text = "hello";

        text.serialize(&mut buf).unwrap();
        let decoded = String::deserialize(&mut buf).unwrap().unwrap();
        assert_eq!(text, decoded);
    }

    #[test]
    fn test_byte_slice_roundtrip() {
        let mut buf = BytesMut::new();
        let data = b"hello";

        data.as_slice().serialize(&mut buf).unwrap();
        let decoded = Vec::<u8>::deserialize(&mut buf).unwrap().unwrap();
        assert_eq!(data.to_vec(), decoded);
    }

    #[test]
    fn test_nan_handling() {
        let mut buf = BytesMut::new();

        f32::NAN.serialize(&mut buf).unwrap();
        let decoded = f32::deserialize(&mut buf).unwrap().unwrap();
        assert!(decoded.is_nan());

        buf.clear();
        f64::NAN.serialize(&mut buf).unwrap();
        let decoded = f64::deserialize(&mut buf).unwrap().unwrap();
        assert!(decoded.is_nan());
    }

    #[test]
    fn test_multiple_values() {
        let mut buf = BytesMut::new();

        42u32.serialize(&mut buf).unwrap();
        "test".serialize(&mut buf).unwrap();
        true.serialize(&mut buf).unwrap();

        assert_eq!(u32::deserialize(&mut buf).unwrap().unwrap(), 42);
        assert_eq!(String::deserialize(&mut buf).unwrap().unwrap(), "test");
        assert_eq!(bool::deserialize(&mut buf).unwrap().unwrap(), true);
    }

    #[test]
    fn test_large_data() {
        let large_vec = vec![42u8; 10000];
        test_roundtrip(large_vec);

        let large_string = "A".repeat(10000);
        test_roundtrip(large_string);
    }

    #[test]
    fn test_empty_buffer_failures() {
        let mut buf = BytesMut::new();

        assert!(u8::deserialize(&mut buf).unwrap().is_none());
        assert!(u32::deserialize(&mut buf).unwrap().is_none());
        assert!(String::deserialize(&mut buf).unwrap().is_none());
        assert!(Vec::<u8>::deserialize(&mut buf).unwrap().is_none());
    }
}
