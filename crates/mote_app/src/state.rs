use std::sync::Arc;

use bevy_ecs::world::World;
use mote_render::{Color, Core, backgroud_color::BackgroundColor};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;
#[cfg(target_arch = "wasm32")]
use winit::platform::web::EventLoopExtWebSys;
use winit::window::Window;

pub struct State {
    window: Arc<Window>,
    core: Core,
}

impl State {
    pub async fn new(window: Arc<Window>, world: &mut World) -> anyhow::Result<Self> {
        let core: Core = Core::new(window.clone(), world).await?;
        Ok(Self { window, core })
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.core.resize(width, height);
    }

    pub fn update(&mut self) {
        self.core.update();
    }

    pub fn render(&mut self, world: &World) -> anyhow::Result<()> {
        self.window.request_redraw();
        self.core.render(world)
    }
}
