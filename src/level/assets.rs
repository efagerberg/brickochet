use bevy::prelude::*;
use serde;

use crate::gameplay::brick;

#[derive(serde::Deserialize, bevy::asset::Asset, bevy::reflect::TypePath, Clone)]
pub struct LevelAsset {
    pub brick_layouts: Vec<brick::assets::BrickLayout>,
}
