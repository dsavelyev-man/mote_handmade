use crate::common::vertex_attribute_info::VertexAttributeInfoTrait;
use mote_codegen::VertexAttributeInfo;

#[repr(C)]
#[derive(Copy, Clone, Debug, VertexAttributeInfo, bytemuck::Pod, bytemuck::Zeroable)]
#[vertex_attribute(offset = 0, shader_location = 0, format = "Float32x3")]
#[vertex_attribute(offset = std::mem::size_of::<[f32; 3]>() as wgpu::BufferAddress, shader_location = 1, format = "Float32x3")]
pub struct Vertex {
    position: [f32; 3],
    color: [f32; 3],
}

pub struct Mesh {
    vertices: Vec<Vertex>,
}

impl Mesh {
    pub fn new() -> Self {
        Self {
            vertices: vec![
                Vertex {
                    position: [0.0, 0.5, 0.0],
                    color: [1.0, 0.0, 0.0],
                },
                Vertex {
                    position: [-0.5, -0.5, 0.0],
                    color: [0.0, 1.0, 0.0],
                },
                Vertex {
                    position: [0.5, -0.5, 0.0],
                    color: [0.0, 0.0, 1.0],
                },
            ],
        }
    }

    pub fn get_vertices(&self) -> &Vec<Vertex> {
        &self.vertices
    }
}
