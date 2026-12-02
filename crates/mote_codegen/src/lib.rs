use proc_macro::TokenStream;

mod vertex_attribute_info;
mod wesl_shader;

#[proc_macro_derive(WeslShader, attributes(wesl))]
pub fn wesl_shader_derive(tokens: TokenStream) -> TokenStream {
    wesl_shader::wesl_shader_derive(tokens)
}

#[proc_macro_derive(VertexAttributeInfo, attributes(vertex_attribute))]
pub fn vertex_attribute_info_derive(tokens: TokenStream) -> TokenStream {
    vertex_attribute_info::vertex_attribute_info_derive(tokens)
}
