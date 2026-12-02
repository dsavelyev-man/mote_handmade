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

    pub fn buffer_usages(&mut self, buffer_usages: BufferUsages) -> &mut Self {
        self.buffer_usages = buffer_usages;
        self
    }

    pub fn build(&self, device: &Device, contents: &[u8]) -> Buffer {
        device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Vertex Buffer"),
            contents,
            usage: self.buffer_usages,
        })
    }

    pub fn vbo(device: &Device, contents: &[u8]) -> Buffer {
        Self::new()
            .buffer_usages(BufferUsages::VERTEX)
            .build(device, contents)
    }
}
