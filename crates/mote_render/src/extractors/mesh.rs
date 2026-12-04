use bevy_ecs::world::World;

use crate::common::vertex::Mesh;

pub struct MeshExtractor;

impl MeshExtractor {
    /// Returns every `Mesh` component in the world.
    pub fn extract(world: &World) -> Vec<&Mesh> {
        let Some(mut query) = world.try_query::<&Mesh>() else {
            return Vec::new();
        };
        query.iter(world).collect()
    }
}
