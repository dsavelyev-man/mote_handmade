use bevy_ecs::world::World;
use mote_codegen::WeslShader;
use wgpu::{Device, RenderPipeline, SurfaceConfiguration};

use crate::{
    Vertex,
    builders::{
        pipeline::PipelineBuilder, pipeline_layout::PipelineLayoutBuilder,
        vertex_buffer_layout::VertexBufferLayoutBuilder,
    },
    common::material::{GpuMaterials, MaterialId},
};

pub trait WeslShader {
    fn new() -> Self
    where
        Self: Sized;
    fn file_path(&self) -> Option<&'static str>;
    fn to_wgsl(&self) -> &'static str;
    fn get_name(&self) -> &'static str;
    fn create_render_pipeline(
        &self,
        gpu_materials: &mut GpuMaterials,
        device: &Device,
        surface_config: &SurfaceConfiguration,
    ) -> RenderPipeline {
        let id = MaterialId(self.get_name());
        gpu_materials.set(
            id,
            device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(self.get_name()),
                source: wgpu::ShaderSource::Wgsl(self.to_wgsl().into()),
            }),
        );

        let module = gpu_materials
            .get(&id)
            .expect("Shader module was just inserted");

        let pipeline_layout = PipelineLayoutBuilder::new().build(device);
        PipelineBuilder::new().build(
            device,
            pipeline_layout,
            module,
            surface_config,
            &[Some(
                VertexBufferLayoutBuilder::new().build::<Vertex>(wgpu::VertexStepMode::Vertex),
            )],
        )
    }
}
