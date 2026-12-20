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
        systems::spawn_bricks.before(gameplay::GameplaySet::Initialize),
    );
}
