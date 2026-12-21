use bevy::prelude::*;

use crate::level::assets;

#[derive(Resource, Clone)]
pub struct CurrentLevel(pub assets::LevelAsset);
