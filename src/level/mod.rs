use bevy::prelude::*;

use crate::{gameplay, states};

pub mod assets;
pub mod mesh_generation;
pub mod resources;
pub mod systems;

#[cfg(test)]
mod tests;

pub fn plugin(app: &mut App) {
    app.add_systems(
        OnEnter(states::GameState::Gameplay),
        systems::setup_scene.before(gameplay::GameplaySet::Initialize),
    );
    app.add_systems(
        OnEnter(states::GameState::Gameplay),
        (systems::setup_level, systems::spawn_bricks)
            .chain()
            .in_set(gameplay::GameplaySet::Initialize)
            .run_if(in_state(states::GameState::Gameplay)),
    );
}
