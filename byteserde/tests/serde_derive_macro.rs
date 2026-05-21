#[cfg(test)]
mod tests {
    use byteserde::{Serializer, Deserializer};
    use bytes::BytesMut;
    use pretty_assertions::assert_eq;

    #[derive(Serializer, Deserializer, PartialEq, Debug)]
    struct TestPrimitives {
        a: u8,
        b: u16,
        c: u32,
        d: u64,
        e: u128,
        f: i8,
        g: i16,
        h: i32,
        i: i64,
        j: i128,
        k: bool,
        l: String,
    }

    #[test]
    fn test_struct_primitives_roundtrip() {
        let original = TestPrimitives {
            a: 1,
            b: 2,
            c: 3,
            d: 4,
            e: 5,
            f: -1,
            g: -2,
            h: -3,
            i: -4,
            j: -5,
            k: true,
            l: "test".to_string(),
        };

        let mut buf = BytesMut::new();
        original.serialize(&mut buf).unwrap();

        let deserialized = TestPrimitives::deserialize(&mut buf).unwrap().unwrap();
        assert_eq!(original, deserialized);
    }

    #[derive(Serializer, Deserializer, PartialEq, Debug)]
    struct Inner {
        x: u8,
        y: u16,
    }

    #[derive(Serializer, Deserializer, PartialEq, Debug)]
    struct TestNested {
        a: Inner,
        b: u32,
    }

    #[test]
    fn test_nested_struct_roundtrip() {
        let original = TestNested {
            a: Inner { x: 10, y: 20 },
            b: 30,
        };

        let mut buf = BytesMut::new();
        original.serialize(&mut buf).unwrap();

        let deserialized = TestNested::deserialize(&mut buf).unwrap().unwrap();
        assert_eq!(original, deserialized);
    }

    #[derive(Serializer, Deserializer, PartialEq, Debug)]
    struct TestVec {
        data: Vec<u8>,
    }

    #[test]
    fn test_vec_roundtrip() {
        let original = TestVec {
            data: vec![1, 2, 3, 4, 5],
        };

        let mut buf = BytesMut::new();
        original.serialize(&mut buf).unwrap();

        let deserialized = TestVec::deserialize(&mut buf).unwrap().unwrap();
        assert_eq!(original, deserialized);
    }

    #[derive(Serializer, Deserializer, PartialEq, Debug)]
    enum TestUnitEnum {
        A,
        B,
        C,
    }

    #[test]
    fn test_unit_enum_roundtrip() {
        let variants = [TestUnitEnum::A, TestUnitEnum::B, TestUnitEnum::C];

        for original in variants {
            let mut buf = BytesMut::new();
            original.serialize(&mut buf).unwrap();

            let deserialized = TestUnitEnum::deserialize(&mut buf).unwrap().unwrap();
            assert_eq!(original, deserialized);
        }
    }

    #[derive(Serializer, Deserializer, PartialEq, Debug)]
    #[repr(u16)]
    enum TestExplicitEnum {
        A = 10,
        B = 20,
        C = 30,
    }

    #[test]
    fn test_explicit_enum_roundtrip() {
        let variants = [
            TestExplicitEnum::A,
            TestExplicitEnum::B,
            TestExplicitEnum::C,
        ];

        for original in variants {
            let mut buf = BytesMut::new();
            original.serialize(&mut buf).unwrap();

            let deserialized = TestExplicitEnum::deserialize(&mut buf).unwrap().unwrap();
            assert_eq!(original, deserialized);
        }
    }

    #[derive(Serializer, Deserializer, PartialEq, Debug)]
    enum TestTupleEnum {
        A(u8, u16),
        B(u32, u64),
        C(String),
    }

    #[test]
    fn test_tuple_enum_roundtrip() {
        let variants = [
            TestTupleEnum::A(1, 2),
            TestTupleEnum::B(3, 4),
            TestTupleEnum::C("test".to_string()),
        ];

        for original in variants {
            let mut buf = BytesMut::new();
            original.serialize(&mut buf).unwrap();

            let deserialized = TestTupleEnum::deserialize(&mut buf).unwrap().unwrap();
            assert_eq!(original, deserialized);
        }
    }

    #[derive(Serializer, Deserializer, PartialEq, Debug)]
    enum TestStructEnum {
        A { x: u8, y: u16 },
        B { data: String },
    }

    #[test]
    fn test_struct_enum_roundtrip() {
        let variants = [
            TestStructEnum::A { x: 10, y: 20 },
            TestStructEnum::B { data: "hello".to_string() },
        ];

        for original in variants {
            let mut buf = BytesMut::new();
            original.serialize(&mut buf).unwrap();

            let deserialized = TestStructEnum::deserialize(&mut buf).unwrap().unwrap();
            assert_eq!(original, deserialized);
        }
    }

    #[test]
    fn test_deserialize_edge_cases() {
        // Insufficient data returns Ok(None).
        let mut insufficient = BytesMut::from(&[1u8][..]);
        assert!(TestPrimitives::deserialize(&mut insufficient).unwrap().is_none());

        // Unknown discriminant returns Ok(None).
        let mut unknown_discriminant = BytesMut::new();
        999u32.serialize(&mut unknown_discriminant).unwrap();
        assert!(TestUnitEnum::deserialize(&mut unknown_discriminant).unwrap().is_none());
    }

    impl Default for TestPrimitives {
        fn default() -> Self {
            Self {
                a: 0,
                b: 0,
                c: 0,
                d: 0,
                e: 0,
                f: 0,
                g: 0,
                h: 0,
                i: 0,
                j: 0,
                k: false,
                l: String::new(),
            }
        }
    }

    #[derive(Serializer, Deserializer, PartialEq, Debug)]
    struct TestTupleStruct(u8, u16, String);

    #[test]
    fn test_tuple_struct_roundtrip() {
        let original = TestTupleStruct(42, 1337, "hello".to_string());

        let mut buf = BytesMut::new();
        original.serialize(&mut buf).unwrap();

        let deserialized = TestTupleStruct::deserialize(&mut buf).unwrap().unwrap();
        assert_eq!(original, deserialized);
    }

    #[derive(Serializer, Deserializer, PartialEq, Debug)]
    struct TestUnitStruct;

    #[test]
    fn test_unit_struct_roundtrip() {
        let original = TestUnitStruct;

        let mut buf = BytesMut::new();
        original.serialize(&mut buf).unwrap();

        let deserialized = TestUnitStruct::deserialize(&mut buf).unwrap().unwrap();
        assert_eq!(original, deserialized);
    }

    #[derive(Serializer, Deserializer, PartialEq, Debug)]
    struct TestNestedTuple(TestTupleStruct, u32);

    #[test]
    fn test_nested_tuple_struct_roundtrip() {
        let original = TestNestedTuple(TestTupleStruct(1, 2, "nested".to_string()), 999);

        let mut buf = BytesMut::new();
        original.serialize(&mut buf).unwrap();

        let deserialized = TestNestedTuple::deserialize(&mut buf).unwrap().unwrap();
        assert_eq!(original, deserialized);
    }
}
