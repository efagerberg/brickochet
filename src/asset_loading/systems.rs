use bevy::prelude::*;

use crate::{asset_loading, states};

pub fn load_assets(mut commands: Commands, asset_server: Res<AssetServer>) {
    let folders = ["bricks/", "audio/", "textures/", "levels/"]
        .into_iter()
        .map(|p| asset_server.load_folder(p))
        .collect();
    commands.insert_resource(asset_loading::resources::PreloadedFolders(folders));
}

pub fn move_to_menu_when_assets_loaded(
    asset_server: Res<AssetServer>,
    folders: Res<asset_loading::resources::PreloadedFolders>,
    mut next_state: ResMut<NextState<states::GameState>>,
) {
    if folders
        .0
        .iter()
        .all(|h| asset_server.is_loaded_with_dependencies(h))
    {
        next_state.set(states::GameState::Menu);
    }
}
