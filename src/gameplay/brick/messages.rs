use bevy::prelude::*;

use crate::gameplay::brick::assets;

#[derive(Message, Clone, Debug)]
pub struct BrickSpawnMessage(pub assets::BrickPlacement);
