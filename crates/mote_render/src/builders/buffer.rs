use wgpu::{Buffer, BufferUsages, Device, util::DeviceExt};

pub struct BufferBuilder {
    buffer_usages: BufferUsages,
    label: Option<&'static str>,
}

impl BufferBuilder {
    pub fn new() -> Self {
        Self {
            buffer_usages: BufferUsages::UNIFORM,
            label: None,
        }
    }

    pub fn set_label(&mut self, label: Option<&'static str>) -> &mut Self {
        self.label = label;

        self
    }

    pub fn buffer_usages(&mut self, buffer_usages: BufferUsages) -> &mut Self {
        self.buffer_usages = buffer_usages;
        self
    }

    pub fn build(&self, device: &Device, contents: &[u8]) -> Buffer {
        device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: self.label,
            contents,
            usage: self.buffer_usages,
        })
    }

    pub fn vbo(device: &Device, contents: &[u8]) -> Buffer {
        Self::new()
            .set_label(Some("Vertex Buffer"))
            .buffer_usages(BufferUsages::VERTEX)
            .build(device, contents)
    }

    pub fn ibo(device: &Device, contents: &[u8]) -> Buffer {
        Self::new()
            .set_label(Some("Index Buffer"))
            .buffer_usages(BufferUsages::INDEX)
            .build(device, contents)
    }
}
