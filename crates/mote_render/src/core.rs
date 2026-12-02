use std::sync::Arc;

use anyhow::Ok;
use bevy_ecs::world::{self, World};
use wgpu::{
    Buffer, BufferUsages, Color, Device, Operations, Queue, Surface, SurfaceConfiguration,
    TextureViewDescriptor, naga::CooperativeRole::A,
};
use winit::window::Window;

use crate::{
    backgroud_color::BackgroundColor,
    build_in_shaders::basic::BASIC_SHADER,
    builders::{
        adapter::AdapterBuilder,
        buffer::BufferBuilder,
        device::DeviceBuilder,
        instance::InstanceBuilder,
        pipeline::PipelineBuilder,
        pipeline_layout::PipelineLayoutBuilder,
        surface_config::{self, SurfaceConfigBuilder},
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
    num_vertices: u32,
}

impl Core {
    pub async fn new(window: Arc<Window>) -> anyhow::Result<Core> {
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

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Shader"),
            source: wgpu::ShaderSource::Wgsl(BASIC_SHADER.into()),
        });
        let pipeline_layout = PipelineLayoutBuilder::new().build(&device);
        let pipeline = PipelineBuilder::new().build(
            &device,
            pipeline_layout,
            shader,
            &surface_config,
            &[Some(
                VertexBufferLayoutBuilder::new().build::<Vertex>(wgpu::VertexStepMode::Vertex),
            )],
        );

        let mesh = Mesh::new();
        let vertex_buffer = BufferBuilder::vbo(&device, bytemuck::cast_slice(mesh.get_vertices()));
        let num_vertices = mesh.get_vertices().len() as u32;

        Ok(Self {
            device,
            surface,
            surface_config,
            queue,
            is_surface_configured: false,
            window,
            render_pipeline: pipeline,
            vertex_buffer,
            num_vertices,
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
            render_pass.draw(0..self.num_vertices, 0..1);
        }

        self.queue.submit(std::iter::once(encoder.finish()));
        self.queue.present(output);
        Ok(())
    }

    pub fn update(&mut self) {}
}
