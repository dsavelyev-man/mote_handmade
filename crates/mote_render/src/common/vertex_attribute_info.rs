pub trait VertexAttributeInfoTrait {
    fn get_info() -> &'static [wgpu::VertexAttribute];
}
