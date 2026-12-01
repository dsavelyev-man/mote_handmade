use proc_macro::TokenStream;

mod wesl_shader;

#[proc_macro_derive(WeslShader, attributes(wesl))]
pub fn wesl_shader_derive(tokens: TokenStream) -> TokenStream {
    wesl_shader::wesl_shader_derive(tokens)
}
