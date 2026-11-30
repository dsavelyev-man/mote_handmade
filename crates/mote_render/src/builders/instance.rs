use wgpu::{Backends, Instance};

pub struct InstanceBuilder {}

impl InstanceBuilder {
    pub fn new() -> Self {
        Self {}
    }

    pub fn build(&self) -> Instance {
        Instance::new(wgpu::InstanceDescriptor {
            #[cfg(not(target_arch = "wasm32"))]
            backends: wgpu::Backends::PRIMARY,
            #[cfg(target_arch = "wasm32")]
            backends: wgpu::Backends::GL,
            flags: Default::default(),
            memory_budget_thresholds: Default::default(),
            backend_options: Default::default(),
            display: None,
        })
    }
}
