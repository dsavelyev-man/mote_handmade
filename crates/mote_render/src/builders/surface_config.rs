use wgpu::{SurfaceCapabilities, SurfaceConfiguration, SurfaceFormatCapabilities, TextureFormat};

pub struct SurfaceConfigBuilder {}

impl SurfaceConfigBuilder {
    pub fn new() -> Self {
        Self {}
    }

    pub fn build(
        &self,
        surface_format: &TextureFormat,
        size: (u32, u32),
        surface_caps: SurfaceCapabilities,
    ) -> SurfaceConfiguration {
        wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format.clone(),
            width: size.0,
            height: size.1,
            present_mode: surface_caps.present_modes[0],
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
            color_space: wgpu::SurfaceColorSpace::Auto,
        }
    }
}
