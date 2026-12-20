use bevy::prelude::*;

use crate::audio;
use crate::gameplay::{brick, playfield};
use crate::{health, level, physics, states};
use rand::seq::SliceRandom;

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
    brick_assets: ResMut<Assets<brick::assets::BrickAsset>>,
    level_assets: Res<Assets<level::assets::LevelDef>>,
    level_catalog: Res<level::resources::LevelCatalog>,
    current_level_catalog_index: Res<level::resources::CurrentLevelCatalogIndex>,
    playfield: Res<level::resources::Playfield>,
) {
    let Some(def) = level_assets.get(&level_catalog.0[current_level_catalog_index.0]) else {
        return;
    };

    let (_, enemy_goal_transform, enemy_goal_collider) = goal_query
        .iter()
        .find(|(goal, _transform, _cuboid)| **goal == playfield::components::Goal::Enemy)
        .expect("Missing enemy goal, cannot spawn brick wall");

    // Dimensions of the wall
    let wall_width = enemy_goal_collider.half_extents.x * 2.0;
    let wall_height = enemy_goal_collider.half_extents.y * 2.0;
    let wall_depth = enemy_goal_collider.half_extents.z * 2.0;

    // Brick size (uniform)
    let brick_size = playfield.brick_size;

    // How many bricks fit
    let bricks_x = (wall_width / brick_size.x).floor() as i32;
    let bricks_y = (wall_height / brick_size.y).floor() as i32;
    let total_bricks = bricks_x * bricks_y;

    // Total grid size
    let total_width = bricks_x as f32 * brick_size.x;
    let total_height = bricks_y as f32 * brick_size.y;

    let brick_handles: Vec<&brick::assets::BrickAsset> = brick_assets.iter().map(|x| x.1).collect();

    let mut rng = rand::rng();
    let mut brick_order: Vec<usize> = (0..total_bricks as usize)
        .map(|i| i % brick_handles.len())
        .collect();
    brick_order.shuffle(&mut rng);

    for (index, asset_index) in (0..total_bricks).zip(brick_order.iter()) {
        let x = index % bricks_x;
        let y = index / bricks_x;

        let pos = Vec3::new(
            enemy_goal_transform.translation.x - total_width * 0.5 + x as f32 * brick_size.x,
            enemy_goal_transform.translation.y - total_height * 0.5 + y as f32 * brick_size.y,
            enemy_goal_transform.translation.z + wall_depth + 0.1,
        );

        let brick_asset = brick_handles[*asset_index];
        spawn_brick(
            &mut commands,
            &mut meshes,
            &mut materials,
            &asset_server,
            pos,
            brick_size,
            brick_asset.clone(),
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
    // Outer black border (slightly larger)
    let border_padding = 0.25;

    let collider = physics::components::PlaneCollider {
        normal: Vec3::Z,
        half_extents: Vec2::new(size.x * 0.5, size.y * 0.5),
    };

    let healthy_color = LinearRgba::rgb(0.0, 1.0, 0.0);
    let critical_color = LinearRgba::rgb(1.0, 0.0, 0.0);

    let sfx_with_handle = brick_asset.collision_sfx.and_then(|sfx| {
        asset_server
            .get_handle::<AudioSource>(&sfx.path)
            .map(|h| (h, sfx.volume))
    });

    let brick_entity = commands
        .spawn((
            Name::new(brick_asset.name),
            brick::components::Brick,
            collider,
            physics::components::StaticBody,
            Transform::from_translation(Vec3::new(
                position.x + collider.half_extents.x,
                position.y + collider.half_extents.y,
                position.z,
            )),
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

    if let Some((handle, volume)) = sfx_with_handle.clone() {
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
