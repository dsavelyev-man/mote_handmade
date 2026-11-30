use wgpu::{Device, PipelineLayout, RenderPipeline};

pub struct PipelineLayoutBuilder {}

impl PipelineLayoutBuilder {
    pub fn new() -> Self {
        Self {}
    }

    pub fn build(&self, device: &Device) -> PipelineLayout {
        device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Render Pipeline Layout"),
            bind_group_layouts: &[],
            immediate_size: 0,
        })
    }
}
