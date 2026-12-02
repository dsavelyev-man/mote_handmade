use wgpu::VertexBufferLayout;

use crate::common::vertex_attribute_info::VertexAttributeInfoTrait;

pub struct VertexBufferLayoutBuilder {}

impl VertexBufferLayoutBuilder {
    pub fn new() -> Self {
        Self {}
    }

    pub fn build<T: VertexAttributeInfoTrait>(
        &self,
        vertex_step_mode: wgpu::VertexStepMode,
    ) -> VertexBufferLayout<'_> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<T>() as wgpu::BufferAddress,
            step_mode: vertex_step_mode,
            attributes: T::get_info(),
        }
    }
}
