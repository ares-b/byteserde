use syn::{spanned::Spanned, DataStruct, Fields, Ident, Result, Index, Generics};
use crate::SerdeMode;

fn serialize_field(field_access: &proc_macro2::TokenStream) -> proc_macro2::TokenStream {
    quote::quote! { #field_access.serialize(buf)?; }
}

fn deserialize_unwrap(field_type: &syn::Type) -> proc_macro2::TokenStream {
    quote::quote! {
        match <#field_type>::deserialize(buf)? {
            Some(__v) => __v,
            None => return Ok(None),
        }
    }
}

fn process_fields(fields: &Fields, mode: SerdeMode) -> Result<Vec<proc_macro2::TokenStream>> {
    let mut result = Vec::new();

    match fields {
        Fields::Named(named_fields) => {
            for field in &named_fields.named {
                let field_name = field
                    .ident
                    .as_ref()
                    .ok_or_else(|| {
                        syn::Error::new(field.span(), "Named field must have an identifier")
                    })?;

                let tokens = match mode {
                    SerdeMode::Serialize => {
                        let field_access = quote::quote! { self.#field_name };
                        serialize_field(&field_access)
                    }
                    SerdeMode::Deserialize => {
                        let unwrap_expr = deserialize_unwrap(&field.ty);
                        quote::quote! { #field_name: #unwrap_expr, }
                    }
                };

                result.push(tokens);
            }
        }
        Fields::Unnamed(unnamed_fields) => {
            for (i, field) in unnamed_fields.unnamed.iter().enumerate() {
                let tokens = match mode {
                    SerdeMode::Serialize => {
                        let index = Index::from(i);
                        let field_access = quote::quote! { self.#index };
                        serialize_field(&field_access)
                    }
                    SerdeMode::Deserialize => deserialize_unwrap(&field.ty),
                };

                result.push(tokens);
            }
        }
        Fields::Unit => {}
    }

    Ok(result)
}

pub fn derive_byteserde_structs(
    ident: &Ident,
    generics: &Generics,
    st: &DataStruct,
    mode: SerdeMode,
) -> syn::Result<proc_macro2::TokenStream> {
    let fields = process_fields(&st.fields, mode)?;
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();

    let trait_name = match mode {
        SerdeMode::Serialize => quote::quote! { ::byteserde::Serializer },
        SerdeMode::Deserialize => quote::quote! { ::byteserde::Deserializer },
    };

    let trait_implementation = match mode {
        SerdeMode::Serialize => quote::quote! {
            fn serialize(&self, buf: &mut ::byteserde::BytesMut) -> ::byteserde::ByteSerdeResult<()> {
                #(#fields)*
                Ok(())
            }
        },
        SerdeMode::Deserialize => {
            match &st.fields {
                Fields::Named(_) => quote::quote! {
                    fn deserialize(buf: &mut ::byteserde::BytesMut) -> ::byteserde::ByteSerdeResult<Option<Self>> {
                        Ok(Some(Self {
                            #(#fields)*
                        }))
                    }
                },
                Fields::Unnamed(_) => {
                    if fields.is_empty() {
                        quote::quote! {
                            fn deserialize(buf: &mut ::byteserde::BytesMut) -> ::byteserde::ByteSerdeResult<Option<Self>> {
                                Ok(Some(Self()))
                            }
                        }
                    } else {
                        quote::quote! {
                            fn deserialize(buf: &mut ::byteserde::BytesMut) -> ::byteserde::ByteSerdeResult<Option<Self>> {
                                Ok(Some(Self(#(#fields),*)))
                            }
                        }
                    }
                }
                Fields::Unit => quote::quote! {
                    fn deserialize(_buf: &mut ::byteserde::BytesMut) -> ::byteserde::ByteSerdeResult<Option<Self>> {
                        Ok(Some(Self))
                    }
                },
            }
        }
    };

    Ok(quote::quote! {
        impl #impl_generics #trait_name for #ident #ty_generics #where_clause {
            #trait_implementation
        }
    })
}
