use bevy::{ecs::system, prelude::*};

use crate::{
    audio,
    gameplay::{brick, playfield},
    health, level, physics, states,
};

pub fn setup_level(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    _level_assets: Res<Assets<level::assets::LevelAsset>>,
) {
    commands.insert_resource(level::resources::CurrentLevel(
        asset_server.load("levels/tutorial.level.ron"),
    ));
}

#[derive(system::SystemParam)]
pub struct LevelData<'w> {
    brick_assets: Res<'w, Assets<brick::assets::BrickAsset>>,
    level_assets: Res<'w, Assets<level::assets::LevelAsset>>,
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
    let Some(level_asset) = level_data.level_assets.get(&level_data.current_level.0) else {
        warn!("No level definition found");
        return;
    };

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
    let raw_brick_placements = level_asset.brick_layouts.iter().flat_map(|layout| {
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
