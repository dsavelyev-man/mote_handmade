use proc_macro::TokenStream;
use quote::{ToTokens, quote};
use syn::{DeriveInput, Error, LitStr, parse_macro_input};

#[derive(Clone, Copy, Debug)]
pub enum VertexFormat {
    Uint8 = 0,
    Uint8x2 = 1,
    Uint8x4 = 2,
    Sint8 = 3,
    Sint8x2 = 4,
    Sint8x4 = 5,
    Unorm8 = 6,
    Unorm8x2 = 7,
    Unorm8x4 = 8,
    Snorm8 = 9,
    Snorm8x2 = 10,
    Snorm8x4 = 11,
    Uint16 = 12,
    Uint16x2 = 13,
    Uint16x4 = 14,
    Sint16 = 15,
    Sint16x2 = 16,
    Sint16x4 = 17,
    Unorm16 = 18,
    Unorm16x2 = 19,
    Unorm16x4 = 20,
    Snorm16 = 21,
    Snorm16x2 = 22,
    Snorm16x4 = 23,
    Float16 = 24,
    Float16x2 = 25,
    Float16x4 = 26,
    Float32 = 27,
    Float32x2 = 28,
    Float32x3 = 29,
    Float32x4 = 30,
    Uint32 = 31,
    Uint32x2 = 32,
    Uint32x3 = 33,
    Uint32x4 = 34,
    Sint32 = 35,
    Sint32x2 = 36,
    Sint32x3 = 37,
    Sint32x4 = 38,
    Float64 = 39,
    Float64x2 = 40,
    Float64x3 = 41,
    Float64x4 = 42,
    Unorm10_10_10_2 = 43,
    Unorm8x4Bgra = 44,
}

impl VertexFormat {
    fn from_str(s: &str) -> Option<Self> {
        match s {
            "Uint8" => Some(Self::Uint8),
            "Uint8x2" => Some(Self::Uint8x2),
            "Uint8x4" => Some(Self::Uint8x4),
            "Sint8" => Some(Self::Sint8),
            "Sint8x2" => Some(Self::Sint8x2),
            "Sint8x4" => Some(Self::Sint8x4),
            "Unorm8" => Some(Self::Unorm8),
            "Unorm8x2" => Some(Self::Unorm8x2),
            "Unorm8x4" => Some(Self::Unorm8x4),
            "Snorm8" => Some(Self::Snorm8),
            "Snorm8x2" => Some(Self::Snorm8x2),
            "Snorm8x4" => Some(Self::Snorm8x4),
            "Uint16" => Some(Self::Uint16),
            "Uint16x2" => Some(Self::Uint16x2),
            "Uint16x4" => Some(Self::Uint16x4),
            "Sint16" => Some(Self::Sint16),
            "Sint16x2" => Some(Self::Sint16x2),
            "Sint16x4" => Some(Self::Sint16x4),
            "Unorm16" => Some(Self::Unorm16),
            "Unorm16x2" => Some(Self::Unorm16x2),
            "Unorm16x4" => Some(Self::Unorm16x4),
            "Snorm16" => Some(Self::Snorm16),
            "Snorm16x2" => Some(Self::Snorm16x2),
            "Snorm16x4" => Some(Self::Snorm16x4),
            "Float16" => Some(Self::Float16),
            "Float16x2" => Some(Self::Float16x2),
            "Float16x4" => Some(Self::Float16x4),
            "Float32" => Some(Self::Float32),
            "Float32x2" => Some(Self::Float32x2),
            "Float32x3" => Some(Self::Float32x3),
            "Float32x4" => Some(Self::Float32x4),
            "Uint32" => Some(Self::Uint32),
            "Uint32x2" => Some(Self::Uint32x2),
            "Uint32x3" => Some(Self::Uint32x3),
            "Uint32x4" => Some(Self::Uint32x4),
            "Sint32" => Some(Self::Sint32),
            "Sint32x2" => Some(Self::Sint32x2),
            "Sint32x3" => Some(Self::Sint32x3),
            "Sint32x4" => Some(Self::Sint32x4),
            "Float64" => Some(Self::Float64),
            "Float64x2" => Some(Self::Float64x2),
            "Float64x3" => Some(Self::Float64x3),
            "Float64x4" => Some(Self::Float64x4),
            "Unorm10_10_10_2" => Some(Self::Unorm10_10_10_2),
            "Unorm8x4Bgra" => Some(Self::Unorm8x4Bgra),
            _ => None,
        }
    }
}

impl ToTokens for VertexFormat {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        let t = match self {
            VertexFormat::Uint8 => quote!(wgpu::VertexFormat::Uint8),
            VertexFormat::Uint8x2 => quote!(wgpu::VertexFormat::Uint8x2),
            VertexFormat::Uint8x4 => quote!(wgpu::VertexFormat::Uint8x4),
            VertexFormat::Sint8 => quote!(wgpu::VertexFormat::Sint8),
            VertexFormat::Sint8x2 => quote!(wgpu::VertexFormat::Sint8x2),
            VertexFormat::Sint8x4 => quote!(wgpu::VertexFormat::Sint8x4),
            VertexFormat::Unorm8 => quote!(wgpu::VertexFormat::Unorm8),
            VertexFormat::Unorm8x2 => quote!(wgpu::VertexFormat::Unorm8x2),
            VertexFormat::Unorm8x4 => quote!(wgpu::VertexFormat::Unorm8x4),
            VertexFormat::Snorm8 => quote!(wgpu::VertexFormat::Snorm8),
            VertexFormat::Snorm8x2 => quote!(wgpu::VertexFormat::Snorm8x2),
            VertexFormat::Snorm8x4 => quote!(wgpu::VertexFormat::Snorm8x4),
            VertexFormat::Uint16 => quote!(wgpu::VertexFormat::Uint16),
            VertexFormat::Uint16x2 => quote!(wgpu::VertexFormat::Uint16x2),
            VertexFormat::Uint16x4 => quote!(wgpu::VertexFormat::Uint16x4),
            VertexFormat::Sint16 => quote!(wgpu::VertexFormat::Sint16),
            VertexFormat::Sint16x2 => quote!(wgpu::VertexFormat::Sint16x2),
            VertexFormat::Sint16x4 => quote!(wgpu::VertexFormat::Sint16x4),
            VertexFormat::Unorm16 => quote!(wgpu::VertexFormat::Unorm16),
            VertexFormat::Unorm16x2 => quote!(wgpu::VertexFormat::Unorm16x2),
            VertexFormat::Unorm16x4 => quote!(wgpu::VertexFormat::Unorm16x4),
            VertexFormat::Snorm16 => quote!(wgpu::VertexFormat::Snorm16),
            VertexFormat::Snorm16x2 => quote!(wgpu::VertexFormat::Snorm16x2),
            VertexFormat::Snorm16x4 => quote!(wgpu::VertexFormat::Snorm16x4),
            VertexFormat::Float16 => quote!(wgpu::VertexFormat::Float16),
            VertexFormat::Float16x2 => quote!(wgpu::VertexFormat::Float16x2),
            VertexFormat::Float16x4 => quote!(wgpu::VertexFormat::Float16x4),
            VertexFormat::Float32 => quote!(wgpu::VertexFormat::Float32),
            VertexFormat::Float32x2 => quote!(wgpu::VertexFormat::Float32x2),
            VertexFormat::Float32x3 => quote!(wgpu::VertexFormat::Float32x3),
            VertexFormat::Float32x4 => quote!(wgpu::VertexFormat::Float32x4),
            VertexFormat::Uint32 => quote!(wgpu::VertexFormat::Uint32),
            VertexFormat::Uint32x2 => quote!(wgpu::VertexFormat::Uint32x2),
            VertexFormat::Uint32x3 => quote!(wgpu::VertexFormat::Uint32x3),
            VertexFormat::Uint32x4 => quote!(wgpu::VertexFormat::Uint32x4),
            VertexFormat::Sint32 => quote!(wgpu::VertexFormat::Sint32),
            VertexFormat::Sint32x2 => quote!(wgpu::VertexFormat::Sint32x2),
            VertexFormat::Sint32x3 => quote!(wgpu::VertexFormat::Sint32x3),
            VertexFormat::Sint32x4 => quote!(wgpu::VertexFormat::Sint32x4),
            VertexFormat::Float64 => quote!(wgpu::VertexFormat::Float64),
            VertexFormat::Float64x2 => quote!(wgpu::VertexFormat::Float64x2),
            VertexFormat::Float64x3 => quote!(wgpu::VertexFormat::Float64x3),
            VertexFormat::Float64x4 => quote!(wgpu::VertexFormat::Float64x4),
            VertexFormat::Unorm10_10_10_2 => quote!(wgpu::VertexFormat::Unorm10_10_10_2),
            VertexFormat::Unorm8x4Bgra => quote!(wgpu::VertexFormat::Unorm8x4Bgra),
        };
        tokens.extend(t);
    }
}

pub fn vertex_attribute_info_derive(tokens: TokenStream) -> TokenStream {
    let input = parse_macro_input!(tokens as DeriveInput);
    expand(input)
        .unwrap_or_else(|e| e.to_compile_error())
        .into()
}

fn expand(input: DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let name = &input.ident;
    let (impl_g, ty_g, where_c) = input.generics.split_for_impl();

    let mut attributes = vec![];
    for attr in &input.attrs {
        if attr.path().is_ident("vertex_attribute") {
            let mut offset: syn::Expr = syn::parse_quote!(0);
            let mut shader_location: u32 = 0;
            let mut format: Option<VertexFormat> = None;

            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("offset") {
                    offset = meta.value()?.parse()?;
                } else if meta.path.is_ident("shader_location") {
                    let s: syn::LitInt = meta.value()?.parse()?;
                    shader_location = s.base10_parse::<u32>()?;
                } else if meta.path.is_ident("format") {
                    let lit: LitStr = meta.value()?.parse()?;
                    format = Some(
                        VertexFormat::from_str(&lit.value())
                            .ok_or_else(|| Error::new_spanned(&lit, "unknown vertex format"))?,
                    );
                } else {
                    return Err(meta.error("unsupported key"));
                }
                Ok(())
            })?;

            let format = format.ok_or_else(|| Error::new_spanned(attr, "missing `format`"))?;
            attributes.push(quote! {
                wgpu::VertexAttribute {
                    format: #format,
                    offset: #offset,
                    shader_location: #shader_location,
                }
            });
        }
    }

    Ok(quote! {
        impl #impl_g VertexAttributeInfoTrait for #name #ty_g #where_c {
            fn get_info() -> &'static [wgpu::VertexAttribute] {
                const ATTRIBUTES: &[wgpu::VertexAttribute] = &[#(#attributes),*];
                ATTRIBUTES
            }
        }
    }
    .into())
}
