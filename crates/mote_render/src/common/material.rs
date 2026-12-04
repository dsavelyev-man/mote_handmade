use std::collections::HashMap;

use bevy_ecs::resource::Resource;
use wgpu::ShaderModule;

use crate::WeslShader;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct MaterialId(pub &'static str);

pub struct GpuMaterials(HashMap<MaterialId, ShaderModule>);

impl GpuMaterials {
    pub fn new() -> Self {
        Self(HashMap::new())
    }

    pub fn get(&self, id: &MaterialId) -> Option<&ShaderModule> {
        self.0.get(&id)
    }

    pub fn delete(&mut self, id: &MaterialId) -> anyhow::Result<()> {
        self.0.remove(&id);
        Ok(())
    }

    pub fn set(&mut self, id: MaterialId, shader_module: ShaderModule) -> &ShaderModule {
        self.0.insert(id, shader_module);

        self.get(&id).unwrap()
    }
}

#[derive(Resource)]
pub struct Materials(HashMap<MaterialId, Box<dyn WeslShader + Sync + Send>>);

impl Materials {
    pub fn new() -> Self {
        Self(HashMap::new())
    }

    pub fn get(&self, id: &MaterialId) -> Option<&(dyn WeslShader + Sync + Send)> {
        self.0.get(&id).map(|shader| shader.as_ref())
    }

    pub fn delete(&mut self, id: &MaterialId) -> anyhow::Result<()> {
        self.0.remove(&id);
        Ok(())
    }

    pub fn set(&mut self, id: MaterialId, shader: Box<dyn WeslShader + Sync + Send>) {
        self.0.insert(id, shader);
    }
}
