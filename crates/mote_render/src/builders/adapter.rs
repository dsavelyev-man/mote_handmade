use wgpu::{Adapter, Instance, RequestAdapterError, Surface, WasmNotSend};

pub struct AdapterBuilder {}

impl AdapterBuilder {
    pub fn new() -> Self {
        Self {}
    }

    pub async fn build(
        &self,
        instance: &Instance,
        surface: &Surface<'_>,
    ) -> Result<Adapter, RequestAdapterError> {
        instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::default(),
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
                apply_limit_buckets: true,
            })
            .await
    }
}
