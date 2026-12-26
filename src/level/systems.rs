use bevy::{core_pipeline, post_process, prelude::*};

use crate::{
    gameplay::{brick, playfield},
    level, states,
};

pub fn setup_current_level_resource(
    asset_server: Res<AssetServer>,
    level_assets: Res<Assets<level::assets::LevelAsset>>,
    mut message_writer: MessageWriter<brick::messages::BrickSpawnMessage>,
) {
    let handle = asset_server.load::<level::assets::LevelAsset>("levels/tutorial.level.ron");
    let Some(level_asset) = level_assets.get(&handle) else {
        warn!("No level definition found");
        return;
    };
    let placements = level_asset
        .brick_layouts
        .iter()
        .flat_map(|layout| layout.placements());
    message_writer.write_batch(placements.map(brick::messages::BrickSpawnMessage));
}

pub fn setup_scene(mut commands: Commands, playfield: Res<playfield::resources::Playfield>) {
    commands.spawn((
        Camera3d::default(),
        Name::new("Camera"),
        Camera {
            clear_color: ClearColorConfig::Custom(Color::BLACK),
            ..default()
        },
        core_pipeline::tonemapping::Tonemapping::TonyMcMapface,
        post_process::bloom::Bloom {
            intensity: 0.05,
            ..default()
        },
        core_pipeline::tonemapping::DebandDither::Enabled,
        Projection::Perspective(PerspectiveProjection {
            fov: std::f32::consts::FRAC_PI_3, // ~60°
            near: 0.1,
            far: 200.0,
            ..default()
        }),
        Transform::from_xyz(0.0, 0.0, playfield.half_size.z + 9.0)
            .looking_at(Vec3::new(0.0, 0.0, -playfield.half_size.z), Vec3::Y),
        bevy_inspector_egui::bevy_egui::PrimaryEguiContext,
        DespawnOnExit(states::GameState::Gameplay),
    ));

    commands.spawn((
        DirectionalLight {
            illuminance: 1000.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_rotation(Quat::from_rotation_x(-0.7)),
        DespawnOnExit(states::GameState::Gameplay),
    ));
}
