use bevy::{core_pipeline, ecs::system, post_process, prelude::*};

use crate::{
    audio,
    gameplay::{ball, brick, paddle, player, playfield},
    health, level, physics, states,
};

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

#[derive(system::SystemParam)]
pub struct LevelData<'w> {
    brick_assets: Res<'w, Assets<brick::assets::BrickAsset>>,
    current_level: Res<'w, level::resources::CurrentLevel>,
}

pub fn spawn_bricks(
    mut commands: Commands,
    goal_query: Query<(
        &playfield::components::Goal,
        &Transform,
        &physics::components::CuboidCollider,
    )>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    asset_server: Res<AssetServer>,
    level_data: LevelData,
) {
    let (_, goal_transform, goal_collider) = goal_query
        .iter()
        .find(|(goal, _, _)| **goal == playfield::components::Goal::Enemy)
        .expect("Missing enemy goal, cannot spawn bricks");

    // Level positions are relative to the center of the enemy goal,
    // pushed in front of it.
    let wall_depth = goal_collider.half_extents.z * 2.0;
    let origin = goal_transform.translation + Vec3::new(0.0, 0.0, wall_depth + 0.1);

    // Lazy: nothing is computed until the loop below pulls from it.
    // Every path ends in the same iterator type, so no Vec/Either/Box is needed.
    let raw_brick_placements = level_data
        .current_level
        .0
        .brick_layouts
        .iter()
        .flat_map(|layout| {
            // (bricks pattern, first center, size, count, bricks per row, column step, row step)
            let (bricks, first, size, count, columns, step_x, step_y) = match layout {
                level::assets::BrickLayout::Manual(p) => (
                    std::slice::from_ref(&p.brick),
                    p.position,
                    p.size,
                    1,
                    1,
                    Vec3::ZERO,
                    Vec3::ZERO,
                ),
                level::assets::BrickLayout::Sequence(sequence) => {
                    let size = sequence.size;
                    let (count, columns, step_x, step_y) = match &sequence.arrangement {
                        level::assets::BrickArrangement::Axis {
                            direction,
                            count,
                            gap,
                        } => {
                            let c = *count as usize;
                            (c, c, *direction * (size + Vec3::splat(*gap)), Vec3::ZERO)
                        }
                        level::assets::BrickArrangement::Grid { width, height, gap } => (
                            *width as usize * *height as usize,
                            *width as usize,
                            Vec3::new(size.x + gap.x, 0.0, 0.0),
                            Vec3::new(0.0, size.y + gap.y, 0.0),
                        ),
                    };
                    (
                        sequence.bricks.as_slice(),
                        sequence.origin,
                        size,
                        count,
                        columns,
                        step_x,
                        step_y,
                    )
                }
            };

            let n = bricks.len();
            let count = if n == 0 || columns == 0 {
                warn!("brick layout is empty or has no bricks");
                0
            } else {
                count
            };

            (0..count).map(move |i| level::assets::BrickPlacement {
                brick: bricks[i % n].clone(),
                position: first + step_x * (i % columns) as f32 + step_y * (i / columns) as f32,
                size,
            })
        });

    for placement in raw_brick_placements {
        let handle: Handle<brick::assets::BrickAsset> = asset_server.load(&placement.brick);
        let Some(asset) = level_data.brick_assets.get(&handle) else {
            error!("missing brick asset: {}", placement.brick);
            continue;
        };

        spawn_brick(
            &mut commands,
            &mut meshes,
            &mut materials,
            &asset_server,
            origin + placement.position,
            placement.size.truncate(),
            asset.clone(),
        );
    }
}

fn spawn_brick(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    asset_server: &Res<AssetServer>,
    position: Vec3,
    size: Vec2,
    brick_asset: brick::assets::BrickAsset,
) {
    let border_padding = 0.25;

    let collider = physics::components::PlaneCollider {
        normal: Vec3::Z,
        half_extents: size * 0.5,
    };

    let healthy_color = LinearRgba::rgb(0.0, 1.0, 0.0);
    let critical_color = LinearRgba::rgb(1.0, 0.0, 0.0);

    let sfx_with_handle = brick_asset
        .collision_sfx
        .map(|sfx| (asset_server.load::<AudioSource>(&sfx.path), sfx.volume));

    let brick_entity = commands
        .spawn((
            Name::new(brick_asset.name),
            brick::components::Brick,
            collider,
            physics::components::StaticBody,
            Transform::from_translation(position), // already the center
            GlobalTransform::default(),
            Mesh3d(meshes.add(Plane3d::new(
                collider.normal,
                collider.half_extents - border_padding,
            ))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::from(healthy_color),
                ..default()
            })),
            health::components::Health {
                max: brick_asset.health,
                current: brick_asset.health,
            },
            health::components::HealthColors {
                max: healthy_color,
                min: critical_color,
                color_type: health::components::HealthColorType::BaseColor,
            },
            health::components::ChangeOnCollision {
                delta: -1,
                affected: health::components::Affects::SelfOnly,
            },
            DespawnOnExit(states::GameState::Gameplay),
        ))
        .id();

    if let Some((handle, volume)) = sfx_with_handle {
        commands
            .entity(brick_entity)
            .insert(audio::components::CollisionSFX { handle, volume });
    }
    if let Some(definition) = brick_asset.ricochet_effect {
        commands
            .entity(brick_entity)
            .insert(brick::components::RicochetEffectConfig { definition });
    }
    if let Some(light_fx) = &brick_asset.light_fx {
        commands
            .entity(brick_entity)
            .insert(brick::components::LightFX(light_fx.clone()));
    }
}

pub fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    asset_server: Res<AssetServer>,
) {
    let playfield_half_size = Vec3::new(10.0, 5.0, 20.0);

    let paddle = spawn_paddle(
        &mut commands,
        &mut meshes,
        &mut materials,
        playfield_half_size,
    );
    let players = vec![paddle];
    spawn_playfield(
        &mut commands,
        &mut meshes,
        &mut materials,
        &players,
        playfield_half_size,
    );
    setup_camera(&mut commands, playfield_half_size);
    setup_lighting(&mut commands);
    spawn_ball(&mut commands, &mut meshes, &mut materials, asset_server);
}

fn spawn_playfield(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    players: &[Entity],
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
    let mesh = level::mesh_generation::generate(level::mesh_generation::outline_geometry(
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
        players,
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

    let playfield = playfield::resources::Playfield {
        ball_distance_near_color: LinearRgba::new(0.25, 0.0, 0.0, 1.0),
        ball_distance_far_color: LinearRgba::new(0.0, 0.125, 0.125, 1.0),
    };
    commands.insert_resource(playfield.clone());
    playfield
}

fn spawn_playfield_walls(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    wall_materials: (Handle<StandardMaterial>, Handle<StandardMaterial>),
    children: &mut Vec<Entity>,
    players: &[Entity],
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
            let (goal, change_on_collision) = match (axis, side) {
                (2, -1.0) => (Some(playfield::components::Goal::Enemy), None),
                (2, 1.0) => (
                    Some(playfield::components::Goal::Player),
                    Some(health::components::ChangeOnCollision {
                        delta: -1,
                        affected: health::components::Affects::Others(players.to_vec()),
                    }),
                ),
                _ => (None, None),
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

            if let Some(goal) = goal {
                commands.entity(wall_entity).insert(goal);
            }
            if let Some(coll) = change_on_collision {
                commands.entity(wall_entity).insert(coll);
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

fn spawn_paddle(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    playfield_half_size: Vec3,
) -> Entity {
    let paddle_half_size = Vec2::new(1.5, 1.0);
    let collider = physics::components::PlaneCollider {
        half_extents: paddle_half_size,
        normal: -Vec3::Z,
    };
    let healthy_color = LinearRgba::rgb(0.0, 0.2, 0.1);
    let critical_color = LinearRgba::rgb(0.5, 0.2, 0.1);
    let paddle_decal_thickness = 0.05;
    let paddle_decal_geometry = level::mesh_generation::Geometry::default()
        .merge(
            &level::mesh_generation::outline_geometry(paddle_half_size, paddle_decal_thickness),
            Mat4::IDENTITY,
        )
        .merge(
            &level::mesh_generation::reticle_geometry(
                paddle_half_size,
                paddle_decal_thickness,
                0.5,
            ),
            Mat4::IDENTITY,
        )
        .merge(
            &level::mesh_generation::outline_geometry(
                Vec2::new(0.25, 0.25),
                paddle_decal_thickness,
            ),
            Mat4::IDENTITY,
        );

    let reticle_mesh = level::mesh_generation::generate(paddle_decal_geometry);
    commands
        .spawn((
            paddle::components::Paddle,
            Name::new("Player Paddle"),
            (
                collider,
                physics::components::Velocity(Vec3::ZERO),
                physics::components::KinematicBody,
            ),
            paddle::components::PaddleMotionRecord::default(),
            paddle::components::PaddleImpactModifiers::starting(),
            Transform::from_xyz(0.0, 0.0, playfield_half_size.z - 2.0),
            GlobalTransform::default(),
            Mesh3d(meshes.add(reticle_mesh)),
            MeshMaterial3d(materials.add(StandardMaterial {
                emissive: healthy_color,
                ..default()
            })),
            health::components::HealthColors {
                max: healthy_color,
                min: critical_color,
                color_type: health::components::HealthColorType::Emissive,
            },
            player::components::Player {},
            health::components::Health {
                max: 10,
                current: 10,
            },
            DespawnOnExit(states::GameState::Gameplay),
            children![(
                Mesh3d(meshes.add(Plane3d::new(
                    // Point towards camera view so player can see it
                    -collider.normal,
                    collider.half_extents,
                ))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: Color::from(LinearRgba::new(0.0, 0.0, 0.0, 0.85)),
                    alpha_mode: AlphaMode::Blend,
                    ..default()
                })),
            )],
        ))
        .id()
}

fn spawn_ball(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    asset_server: Res<AssetServer>,
) {
    let ball_modifiers = ball::components::BallModifiers::starting();
    let ball_texture_handle = asset_server.get_handle("textures/ball.png").unwrap();
    let ball_material = materials.add(StandardMaterial {
        base_color_texture: Some(ball_texture_handle),
        base_color: Color::srgba(1.0, 1.0, 1.0, 0.95), // tint, WHITE means no tint so texture colors show as-is
        emissive: LinearRgba::rgb(0.01, 0.02, 0.01),
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    commands.spawn((
        ball_modifiers,
        Name::new("Ball"),
        physics::components::Curve::default(),
        physics::components::Velocity(ball_modifiers.base_velocity),
        physics::components::SphereCollider {
            radius: ball_modifiers.base_radius,
        },
        physics::components::DynamicBody,
        Transform::default(),
        GlobalTransform::default(),
        Mesh3d(meshes.add(Sphere::new(ball_modifiers.base_radius))),
        MeshMaterial3d(ball_material),
        DespawnOnExit(states::GameState::Gameplay),
        audio::components::CollisionSFX {
            handle: asset_server
                .get_handle::<AudioSource>("audio/tennisBallHit.ogg")
                .unwrap(),
            volume: 1.0,
        },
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
