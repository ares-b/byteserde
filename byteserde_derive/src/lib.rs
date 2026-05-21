mod structs;
mod enums;

use syn::{
    DeriveInput,
    Data::{Struct, Enum}
};

#[derive(Copy, Clone)]
enum SerdeMode {
    Deserialize,
    Serialize
}

#[proc_macro_derive(Serializer, attributes(serde))]
pub fn byteserde_serializer_derive_macro(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    byteserde_derive_macro(item, SerdeMode::Serialize)
}

#[proc_macro_derive(Deserializer, attributes(serde))]
pub fn byteserde_deserializer_derive_macro(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    byteserde_derive_macro(item, SerdeMode::Deserialize)
}

fn byteserde_derive_macro(item: proc_macro::TokenStream, mode: SerdeMode) -> proc_macro::TokenStream {
    let mut ast: DeriveInput = syn::parse2(item.into())
        .expect("byteserde: failed to parse derive input");

    match &mut ast.data {
        Struct(st) => structs::derive_byteserde_structs(&ast.ident, &ast.generics, st, mode)
            .expect("Struct derivation failed")
            .into(),
        Enum(en) => enums::derive_byteserde_enums(&ast.ident, &ast.generics, &ast.attrs, en, mode)
            .expect("Enum derivation failed")
            .into(),
        _ => panic!("Codec can only be derived for structs and enums"),
    }
}