use wgpu::{Buffer, BufferUsages, Device, util::DeviceExt};

pub struct BufferBuilder {
    buffer_usages: BufferUsages,
}

impl BufferBuilder {
    pub fn new() -> Self {
        Self {
            buffer_usages: BufferUsages::UNIFORM,
        }
    }

    pub fn buffer_usages(&mut self, buffer_usages: BufferUsages) {
        self.buffer_usages = buffer_usages
    }

    pub fn build(&self, device: &Device, contents: &'static [u8]) -> Buffer {
        device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Vertex Buffer"),
            contents,
            usage: self.buffer_usages,
        })
    }
}
