use syn::{DataEnum, Fields, Ident, Variant, Attribute, Meta, Lit, Expr, Result, Generics};
use quote::quote;
use crate::SerdeMode;
use syn::spanned::Spanned;
use proc_macro2::TokenStream;

#[derive(Debug, Clone, Copy)]
enum TypeLimits {
    Unsigned(u128),
    Signed(i128),
}

impl TypeLimits {
    fn new(type_str: &str) -> Self {
        match type_str {
            "u8"    => Self::Unsigned(u8::MAX as u128),
            "u16"   => Self::Unsigned(u16::MAX as u128),
            "u32"   => Self::Unsigned(u32::MAX as u128),
            "u64"   => Self::Unsigned(u64::MAX as u128),
            "u128"  => Self::Unsigned(u128::MAX),
            "usize" => Self::Unsigned(usize::MAX as u128),
            "i8"    => Self::Signed(i8::MAX as i128),
            "i16"   => Self::Signed(i16::MAX as i128),
            "i32"   => Self::Signed(i32::MAX as i128),
            "i64"   => Self::Signed(i64::MAX as i128),
            "i128"  => Self::Signed(i128::MAX),
            "isize" => Self::Signed(isize::MAX as i128),
            _       => Self::Unsigned(u32::MAX as u128),
        }
    }

    fn contains(self, value: u64) -> bool {
        match self {
            Self::Unsigned(max) => value as u128 <= max,
            Self::Signed(max)   => value as i128 <= max && value as i128 >= 0,
        }
    }

    fn max_value(self) -> u128 {
        match self {
            Self::Unsigned(max) => max,
            Self::Signed(max)   => max as u128,
        }
    }
}

fn extract_repr_type(attrs: &[Attribute]) -> String {
    for attr in attrs {
        if attr.path().is_ident("repr") {
            if let Meta::List(meta_list) = &attr.meta {
                if let Some(proc_macro2::TokenTree::Ident(ident)) =
                    meta_list.tokens.clone().into_iter().next()
                {
                    let type_str = ident.to_string();
                    return match type_str.as_str() {
                        "u8" | "u16" | "u32" | "u64" | "u128" | "usize"
                        | "i8" | "i16" | "i32" | "i64" | "i128" | "isize" => type_str,
                        _ => "u8".to_string(),
                    };
                }
            }
        }
    }
    "u8".to_string()
}

fn validate_discriminant(value: u64, repr_type: &str, span: proc_macro2::Span) -> Result<()> {
    if !TypeLimits::new(repr_type).contains(value) {
        let max = TypeLimits::new(repr_type).max_value();
        return Err(syn::Error::new(
            span,
            format!(
                "Discriminant value {} exceeds maximum {} for type {}",
                value, max, repr_type
            ),
        ));
    }
    Ok(())
}

fn create_typed_literal(value: u64, type_str: &str) -> TokenStream {
    let literal = match type_str {
        "u8"    => format!("{}u8", value),
        "u16"   => format!("{}u16", value),
        "u32"   => format!("{}u32", value),
        "u64"   => format!("{}u64", value),
        "u128"  => format!("{}u128", value),
        "usize" => format!("{}usize", value),
        "i8"    => format!("{}i8", value),
        "i16"   => format!("{}i16", value),
        "i32"   => format!("{}i32", value),
        "i64"   => format!("{}i64", value),
        "i128"  => format!("{}i128", value),
        "isize" => format!("{}isize", value),
        _       => return quote! { (#value as #type_str) },
    };
    literal.parse().expect("byteserde: failed to parse typed literal")
}

fn parse_discriminant(variant: &Variant, repr_type: &str) -> Result<Option<TokenStream>> {
    let (_, expr) = match &variant.discriminant {
        Some(discriminant) => discriminant,
        None => return Ok(None),
    };

    match expr {
        Expr::Lit(expr_lit) => {
            if let Lit::Int(lit_int) = &expr_lit.lit {
                let value = lit_int
                    .base10_parse::<u64>()
                    .map_err(|_| syn::Error::new(lit_int.span(), "Invalid integer discriminant"))?;

                validate_discriminant(value, repr_type, lit_int.span())?;
                Ok(Some(create_typed_literal(value, repr_type)))
            } else {
                Err(syn::Error::new(
                    expr_lit.lit.span(),
                    "Only integer discriminants are supported",
                ))
            }
        }
        _ => Err(syn::Error::new(
            expr.span(),
            "Only literal integer discriminants are supported",
        )),
    }
}

fn process_variant_fields(fields: &Fields, mode: SerdeMode) -> (TokenStream, Vec<TokenStream>) {
    match fields {
        Fields::Unit => (quote! {}, Vec::new()),

        Fields::Named(fields) => {
            let names: Vec<_> = fields
                .named
                .iter()
                .map(|f| f.ident.as_ref().unwrap().clone())
                .collect();

            match mode {
                SerdeMode::Serialize => {
                    let pattern = quote! { { #(#names),* } };
                    let encodings = names
                        .iter()
                        .map(|name| quote! { #name.serialize(buf)?; })
                        .collect();
                    (pattern, encodings)
                }
                SerdeMode::Deserialize => {
                    let field_inits: Vec<_> = fields
                        .named
                        .iter()
                        .map(|f| {
                            let name = f.ident.as_ref().unwrap();
                            let ty = &f.ty;
                            quote! {
                                #name: match <#ty>::deserialize(buf)? {
                                    Some(__v) => __v,
                                    None => return Ok(None),
                                },
                            }
                        })
                        .collect();
                    (quote! { { #(#field_inits)* } }, Vec::new())
                }
            }
        }

        Fields::Unnamed(fields) => match mode {
            SerdeMode::Serialize => {
                let names: Vec<_> = (0..fields.unnamed.len())
                    .map(|i| Ident::new(&format!("field_{i}"), fields.unnamed[i].span()))
                    .collect();
                let pattern = quote! { ( #(#names),* ) };
                let encodings = names
                    .iter()
                    .map(|name| quote! { #name.serialize(buf)?; })
                    .collect();
                (pattern, encodings)
            }
            SerdeMode::Deserialize => {
                let deserializations: Vec<_> = fields
                    .unnamed
                    .iter()
                    .map(|f| {
                        let ty = &f.ty;
                        quote! {
                            match <#ty>::deserialize(buf)? {
                                Some(__v) => __v,
                                None => return Ok(None),
                            }
                        }
                    })
                    .collect();
                (quote! { ( #(#deserializations),* ) }, Vec::new())
            }
        },
    }
}

fn process_variant(
    variant: &Variant,
    variant_index: u32,
    repr_type: &str,
    mode: SerdeMode,
) -> Result<TokenStream> {
    let variant_ident = &variant.ident;

    let discriminant = parse_discriminant(variant, repr_type)?.unwrap_or_else(|| {
        validate_discriminant(variant_index as u64, repr_type, variant.ident.span())
            .expect("byteserde: too many enum variants for the chosen repr type");
        create_typed_literal(variant_index as u64, repr_type)
    });

    let (field_pattern, field_encodings) = process_variant_fields(&variant.fields, mode);

    match mode {
        SerdeMode::Serialize => Ok(quote! {
            Self::#variant_ident #field_pattern => {
                #discriminant.serialize(buf)?;
                #(#field_encodings)*
            }
        }),
        SerdeMode::Deserialize => Ok(quote! {
            tag if tag == #discriminant => Ok(Some(Self::#variant_ident #field_pattern)),
        }),
    }
}

pub fn derive_byteserde_enums(
    ident: &Ident,
    generics: &Generics,
    attrs: &[Attribute],
    en: &DataEnum,
    mode: SerdeMode,
) -> Result<TokenStream> {
    let repr_type = extract_repr_type(attrs);
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();

    let arms: Result<Vec<_>> = en
        .variants
        .iter()
        .enumerate()
        .map(|(idx, variant)| process_variant(variant, idx as u32, &repr_type, mode))
        .collect();

    let arms = arms?;
    let repr_token: TokenStream = repr_type.parse().unwrap();

    let trait_name = match mode {
        SerdeMode::Serialize => quote! { ::byteserde::Serializer },
        SerdeMode::Deserialize => quote! { ::byteserde::Deserializer },
    };

    let implementation = match mode {
        SerdeMode::Serialize => quote! {
            fn serialize(&self, buf: &mut ::byteserde::BytesMut) -> ::byteserde::ByteSerdeResult<()> {
                match self {
                    #(#arms)*
                }
                Ok(())
            }
        },
        SerdeMode::Deserialize => quote! {
            fn deserialize(buf: &mut ::byteserde::BytesMut) -> ::byteserde::ByteSerdeResult<Option<Self>> {
                let tag = match <#repr_token>::deserialize(buf)? {
                    Some(__v) => __v,
                    None => return Ok(None),
                };
                match tag {
                    #(#arms)*
                    _ => Ok(None),
                }
            }
        },
    };

    Ok(quote! {
        impl #impl_generics #trait_name for #ident #ty_generics #where_clause {
            #implementation
        }
    })
}
