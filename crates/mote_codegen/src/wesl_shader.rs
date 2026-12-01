use proc_macro::TokenStream;
use quote::quote;
use syn::{
    Data, DeriveInput, Fields,
    parse::{Parse, ParseStream},
    parse_macro_input,
};

pub fn wesl_shader_derive(tokens: TokenStream) -> TokenStream {
    let input = parse_macro_input!(tokens as DeriveInput);
    expand(input)
        .unwrap_or_else(|e| e.to_compile_error())
        .into()
}

fn expand(input: DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let name = &input.ident;
    let (impl_g, ty_g, where_c) = input.generics.split_for_impl();

    // Container attribute: #[describe(prefix = "...")]
    let mut path = String::new();
    for attr in &input.attrs {
        if attr.path().is_ident("wesl") {
            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("path") {
                    let s: syn::LitStr = meta.value()?.parse()?;
                    path = s.value();
                    Ok(())
                } else {
                    Err(meta.error("expected `path`"))
                }
            })?;
        }
    }

    let Data::Struct(data) = &input.data else {
        return Err(syn::Error::new_spanned(name, "Wesl supports structs only"));
    };
    let Fields::Named(fields) = &data.fields else {
        return Err(syn::Error::new_spanned(name, "named fields required"));
    };

    Ok(quote! {
        impl #impl_g WeslShader for #name #ty_g #where_c {
            fn to_wgsl(&self) -> &'static str {
                stringify!(#name)
            }

            fn file_path(&self) -> Option<&'static str> {
                Some(stringify!(#path))
            }
        }
    }
    .into())
}
