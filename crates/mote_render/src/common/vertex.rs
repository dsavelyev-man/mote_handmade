use crate::common::{material::MaterialId, vertex_attribute_info::VertexAttributeInfoTrait};
use bevy_ecs::component::Component;
use mote_codegen::VertexAttributeInfo;

#[repr(C)]
#[derive(Copy, Clone, Debug, VertexAttributeInfo, bytemuck::Pod, bytemuck::Zeroable)]
#[vertex_attribute(offset = 0, shader_location = 0, format = "Float32x3")]
#[vertex_attribute(offset = std::mem::size_of::<[f32; 3]>() as wgpu::BufferAddress, shader_location = 1, format = "Float32x3")]
pub struct Vertex {
    position: [f32; 3],
    color: [f32; 3],
}

#[derive(Component)]
pub struct Mesh {
    vertices: Vec<Vertex>,
    indices: Vec<u16>,
    material: MaterialId,
}

impl Mesh {
    pub fn new() -> Self {
        Self {
            vertices: vec![
                Vertex {
                    position: [-0.0868241, 0.49240386, 0.0],
                    color: [0.5, 0.0, 0.5],
                }, // A
                Vertex {
                    position: [-0.49513406, 0.06958647, 0.0],
                    color: [0.5, 0.0, 0.5],
                }, // B
                Vertex {
                    position: [-0.21918549, -0.44939706, 0.0],
                    color: [0.5, 0.0, 0.5],
                }, // C
                Vertex {
                    position: [0.35966998, -0.3473291, 0.0],
                    color: [0.5, 0.0, 0.5],
                }, // D
                Vertex {
                    position: [0.44147372, 0.2347359, 0.0],
                    color: [0.5, 0.0, 0.5],
                }, // E
            ],
            indices: vec![0, 1, 4, 1, 2, 4, 2, 3, 4],
            material: MaterialId("Default"),
        }
    }

    pub fn new2() -> Self {
        Self {
            vertices: vec![
                Vertex {
                    position: [-0.038241, 0.49240386, 0.0],
                    color: [0.1, 0.0, 0.5],
                }, // A
                Vertex {
                    position: [-0.39513406, 0.96958647, 0.0],
                    color: [0.1, 0.0, 0.5],
                }, // B
                Vertex {
                    position: [-0.11918549, -0.44939706, 0.0],
                    color: [0.1, 0.0, 0.5],
                }, // C
                Vertex {
                    position: [0.35966998, -0.3473291, 0.0],
                    color: [0.1, 0.0, 0.5],
                }, // D
                Vertex {
                    position: [0.44147372, 0.2347359, 0.0],
                    color: [0.1, 0.0, 0.5],
                }, // E
            ],
            indices: vec![0, 1, 4, 1, 2, 4, 2, 3, 4],
            material: MaterialId("Default"),
        }
    }

    pub fn get_vertices(&self) -> &Vec<Vertex> {
        &self.vertices
    }

    pub fn get_indices(&self) -> &Vec<u16> {
        &self.indices
    }
}
