use wgpu::{Adapter, Device, Queue};

pub struct DeviceBuilder {}

impl DeviceBuilder {
    pub fn new() -> Self {
        Self {}
    }

    pub async fn build(&self, adapter: &Adapter) -> (Device, Queue) {
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: None,
                required_features: wgpu::Features::empty(),
                experimental_features: wgpu::ExperimentalFeatures::disabled(),
                required_limits: if cfg!(target_arch = "wasm32") {
                    wgpu::Limits::downlevel_webgl2_defaults()
                } else {
                    wgpu::Limits::default()
                },
                memory_hints: Default::default(),
                trace: wgpu::Trace::Off,
            })
            .await
            .unwrap();

        (device, queue)
    }
}
