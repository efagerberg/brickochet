use bevy::prelude::*;

use crate::level::assets;

#[derive(Resource, Default)]
pub struct CurrentLevel(pub Handle<assets::LevelAsset>);
