use bevy::{asset::LoadedFolder, prelude::*};

#[derive(Resource)]
pub struct PreloadedFolders(pub Vec<Handle<LoadedFolder>>);
