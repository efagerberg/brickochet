use bevy::prelude::*;

use crate::level::assets;

#[derive(Resource, Default)]
pub struct LevelCatalog(pub Vec<Handle<assets::LevelDef>>);

#[derive(Resource)]
pub struct CurrentLevelCatalogIndex(pub usize);
