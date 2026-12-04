use std::sync::Arc;

use anyhow::Ok;
use bevy_ecs::world::{self, World};
use wgpu::{
    Buffer, Color, Device, Operations, Queue, Surface, SurfaceConfiguration, TextureViewDescriptor,
};
use winit::window::Window;

use crate::{
    GpuMaterials, WeslShader,
    backgroud_color::BackgroundColor,
    build_in_shaders::default_shader::DefaultShader,
    builders::{
        adapter::AdapterBuilder, buffer::BufferBuilder, device::DeviceBuilder,
        instance::InstanceBuilder, pipeline::PipelineBuilder,
        pipeline_layout::PipelineLayoutBuilder, surface_config::SurfaceConfigBuilder,
        vertex_buffer_layout::VertexBufferLayoutBuilder,
    },
    common::vertex::{Mesh, Vertex},
};

pub struct Core {
    device: Device,
    surface: Surface<'static>,
    surface_config: SurfaceConfiguration,
    queue: Queue,
    is_surface_configured: bool,
    window: Arc<Window>,
    render_pipeline: wgpu::RenderPipeline,
    vertex_buffer: Buffer,
    index_buffer: Buffer,
    vertex_count: u32,
    index_count: u32,
    gpu_materials: GpuMaterials,
}

impl Core {
    pub async fn new(window: Arc<Window>, world: &mut World) -> anyhow::Result<Core> {
        let size = window.inner_size();

        let instance = InstanceBuilder::new().build();
        let surface = instance.create_surface(window.clone()).unwrap();
        let adapter = AdapterBuilder::new().build(&instance, &surface).await?;
        let (device, queue) = DeviceBuilder::new().build(&adapter).await;
        let surface_caps = surface.get_capabilities(&adapter);
        let surface_format = surface_caps
            .formats
            .iter()
            .find(|f| f.is_srgb())
            .copied()
            .unwrap_or(surface_caps.formats[0]);
        let surface_config = SurfaceConfigBuilder::new().build(
            &surface_format,
            (size.width, size.height),
            surface_caps,
        );

        let mut gpu_materials = GpuMaterials::new();

        // let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        //     label: Some("Shader"),
        //     source: wgpu::ShaderSource::Wgsl(BASIC_SHADER.into()),
        // });
        // let pipeline_layout = PipelineLayoutBuilder::new().build(&device);
        // let pipeline = PipelineBuilder::new().build(
        //     &device,
        //     pipeline_layout,
        //     &shader,
        //     &surface_config,
        //     &[Some(
        //         VertexBufferLayoutBuilder::new().build::<Vertex>(wgpu::VertexStepMode::Vertex),
        //     )],
        // );
        let render_pipeline = DefaultShader::new().create_render_pipeline(
            &mut gpu_materials,
            &device,
            &surface_config,
        );

        let (vertex_buffer, index_buffer, vertex_count, index_count) =
            Self::create_vbo_ibo_buffers(&device, world);

        Ok(Self {
            device,
            surface,
            surface_config,
            queue,
            is_surface_configured: false,
            window,
            render_pipeline,
            vertex_buffer,
            index_buffer,
            vertex_count,
            index_count,
            gpu_materials: gpu_materials,
        })
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if width > 0 && height > 0 {
            self.surface_config.width = width;
            self.surface_config.height = height;
            self.surface.configure(&self.device, &self.surface_config);
            self.is_surface_configured = true;
        }
    }

    pub fn create_vbo_ibo_buffers(
        device: &Device,
        world: &mut World,
    ) -> (Buffer, Buffer, u32, u32) {
        let mut meshes = world.query::<&Mesh>();
        let mut contents_vert: Vec<Vertex> = vec![];
        let mut contents_indices: Vec<u16> = vec![];

        for mesh in meshes.iter_mut(world) {
            // Each mesh's indices are relative to its own vertices, so shift them
            // by the number of vertices already in the combined buffer.
            let base = contents_vert.len() as u16;
            contents_vert.extend_from_slice(mesh.get_vertices());
            contents_indices.extend(mesh.get_indices().iter().map(|i| i + base));
        }

        let vertex_buffer = BufferBuilder::vbo(&device, bytemuck::cast_slice(&contents_vert));
        let index_buffer = BufferBuilder::ibo(&device, bytemuck::cast_slice(&contents_indices));

        println!("{:?}", contents_vert.len());
        (
            vertex_buffer,
            index_buffer,
            contents_vert.len() as u32,
            contents_indices.len() as u32,
        )
    }

    pub fn render(&mut self, world: &World) -> anyhow::Result<()> {
        if !self.is_surface_configured {
            return Ok(());
        }

        let output = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(surface_texture) => surface_texture,
            wgpu::CurrentSurfaceTexture::Suboptimal(surface_texture) => surface_texture,
            wgpu::CurrentSurfaceTexture::Timeout
            | wgpu::CurrentSurfaceTexture::Occluded
            | wgpu::CurrentSurfaceTexture::Validation => {
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Outdated => {
                self.surface.configure(&self.device, &self.surface_config);
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Lost => {
                anyhow::bail!("Lost Device")
            }
        };

        let view = output
            .texture
            .create_view(&TextureViewDescriptor::default());

        let mut encoder =
            self.device
                .create_command_encoder(&wgpu::wgt::CommandEncoderDescriptor {
                    label: Some("Render Encoder"),
                });

        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations {
                        load: wgpu::LoadOp::Clear(match BackgroundColor::extract(world) {
                            Some(v) => v.color.to_wgpu(),
                            None => Color::BLACK,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

            render_pass.set_pipeline(&self.render_pipeline);
            render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
            render_pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint16);
            render_pass.draw_indexed(0..self.index_count, 0, 0..1);
        }

        self.queue.submit(std::iter::once(encoder.finish()));
        self.queue.present(output);
        Ok(())
    }

    pub fn update(&mut self) {}
}
