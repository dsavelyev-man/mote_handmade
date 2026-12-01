use bevy_ecs::{component::Component, resource::Resource, world::World};

use crate::common::color::Color;

#[derive(Resource)]
pub struct BackgroundColor {
    pub color: Color,
}

impl BackgroundColor {
    pub fn extract(world: &World) -> Option<&BackgroundColor> {
        let res = world.get_resource::<BackgroundColor>();
        res
    }
}
