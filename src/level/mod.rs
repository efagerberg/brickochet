use bevy::prelude::*;

use crate::{gameplay, states};

pub mod assets;
pub mod resources;
pub mod systems;

#[cfg(test)]
mod tests;

pub fn plugin(app: &mut App) {
    app.add_systems(
        OnEnter(states::GameState::Gameplay),
        systems::setup_current_level_resource.before(gameplay::GameplaySet::Initialize),
    )
    .add_systems(
        OnEnter(states::GameState::Gameplay),
        systems::setup_scene.in_set(gameplay::GameplaySet::Initialize),
    );
}
