use bevy::{core_pipeline, post_process, prelude::*};

use crate::{gameplay::playfield, level, physics, states, utils};

pub fn setup_level(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    level_assets: Res<Assets<level::assets::LevelAsset>>,
) {
    let handle = asset_server.load::<level::assets::LevelAsset>("levels/tutorial.level.ron");
    let Some(level_asset) = level_assets.get(&handle) else {
        warn!("No level definition found");
        return;
    };
    commands.insert_resource(level::resources::CurrentLevel(level_asset.clone()));
}

pub fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let playfield_half_size = Vec3::new(10.0, 5.0, 20.0);
    let playfield = spawn_playfield(
        &mut commands,
        &mut meshes,
        &mut materials,
        playfield_half_size,
    );
    commands.insert_resource(playfield);
    setup_camera(&mut commands, playfield_half_size);
    setup_lighting(&mut commands);
}

fn spawn_playfield(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    half_size: Vec3,
) -> playfield::resources::Playfield {
    let wall_material = materials.add(Color::srgb(0.0, 0.0, 0.0));
    let clear_wall_material = materials.add(Color::srgba(0.0, 0.0, 0.0, 0.0));

    let line_thickness = 0.25;

    let mut children = vec![];

    let line_highlight_color = LinearRgba::rgb(0.0, 0.4, 0.2);

    let line_material = materials.add(StandardMaterial {
        emissive: line_highlight_color,
        ..default()
    });
    let mesh = utils::mesh_generation::generate(utils::mesh_generation::outline_geometry(
        half_size.truncate(),
        line_thickness,
    ));
    let mesh = meshes.add(mesh);

    children.push(
        commands
            .spawn((
                playfield::components::DepthLine,
                Name::new("Depth Line"),
                Mesh3d(mesh),
                MeshMaterial3d(line_material.clone()),
                Transform::from_xyz(0.0, 0.0, half_size.z),
            ))
            .id(),
    );

    spawn_playfield_walls(
        commands,
        meshes,
        (wall_material.clone(), clear_wall_material.clone()),
        &mut children,
        half_size,
        0.1,
    );

    let parent_entity = commands
        .spawn((
            Name::new("Playfield"),
            Transform::default(),
            GlobalTransform::default(),
            DespawnOnExit(states::GameState::Gameplay),
        ))
        .id();
    for &child in &children {
        commands.entity(parent_entity).add_child(child);
    }

    playfield::resources::Playfield {
        ball_distance_near_color: LinearRgba::new(0.25, 0.0, 0.0, 1.0),
        ball_distance_far_color: LinearRgba::new(0.0, 0.125, 0.125, 1.0),
        half_size,
    }
}

fn spawn_playfield_walls(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    wall_materials: (Handle<StandardMaterial>, Handle<StandardMaterial>),
    children: &mut Vec<Entity>,
    playfield_half_size: Vec3,
    wall_thickness: f32,
) {
    let (solid_wall_material, clear_wall_material) = wall_materials;
    // axis 0 = X, 1 = Y, 2 = Z
    for (axis, size) in [
        // X walls (left/right)
        (
            0,
            Vec3::new(
                wall_thickness,
                2.0 * playfield_half_size.y,
                2.0 * playfield_half_size.z,
            ),
        ),
        // Y walls (floor/ceiling)
        (
            1,
            Vec3::new(
                2.0 * playfield_half_size.x,
                wall_thickness,
                2.0 * playfield_half_size.z,
            ),
        ),
        // Z walls (back/front)
        (
            2,
            Vec3::new(
                2.0 * playfield_half_size.x,
                2.0 * playfield_half_size.y,
                wall_thickness,
            ),
        ),
    ] {
        // For each side: -1 or +1
        for &side in &[-1.0, 1.0] {
            let translation = match axis {
                0 => Vec3::new(side * playfield_half_size.x, 0.0, 0.0),
                1 => Vec3::new(0.0, side * playfield_half_size.y, 0.0),
                2 => Vec3::new(0.0, 0.0, side * playfield_half_size.z),
                _ => Vec3::ZERO,
            };

            let name = match (axis, side) {
                (0, -1.0) => "Left",
                (0, 1.0) => "Right",
                (1, -1.0) => "Floor",
                (1, 1.0) => "Ceiling",
                (2, -1.0) => "Near",
                (2, 1.0) => "Far",
                _ => "Wall",
            };

            let material = if (axis, side) == (2, 1.0) {
                &clear_wall_material
            } else {
                &solid_wall_material
            };

            let wall_entity = commands
                .spawn((
                    Name::new(name),
                    Mesh3d(meshes.add(Cuboid::new(size.x, size.y, size.z))),
                    MeshMaterial3d(material.clone()),
                    Transform::from_translation(translation),
                    physics::components::CuboidCollider {
                        half_extents: size * 0.5,
                    },
                    physics::components::StaticBody,
                ))
                .id();

            if (axis, side) == (2, -1.0) {
                commands
                    .entity(wall_entity)
                    .insert(playfield::components::EnemyGoal);
            }
            if (axis, side) == (2, 1.0) {
                commands
                    .entity(wall_entity)
                    .insert(playfield::components::PlayerGoal);
            }
            children.push(wall_entity);
        }
    }
}

fn setup_camera(commands: &mut Commands, playfield_half_size: Vec3) {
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
        Transform::from_xyz(0.0, 0.0, playfield_half_size.z + 9.0)
            .looking_at(Vec3::new(0.0, 0.0, -playfield_half_size.z), Vec3::Y),
        bevy_inspector_egui::bevy_egui::PrimaryEguiContext,
        DespawnOnExit(states::GameState::Gameplay),
    ));
}

fn setup_lighting(commands: &mut Commands) {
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
