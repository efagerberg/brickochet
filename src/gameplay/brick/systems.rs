use bevy::prelude::*;

use crate::{
    audio,
    gameplay::{
        brick::{self, key_frames, messages},
        paddle, player, playfield,
    },
    health, physics, states,
};

type PaddleQueryFilter = (
    With<paddle::components::Paddle>,
    With<player::components::Player>,
);

const PLAYER_POSITION_OFFSET: f32 = 0.2;

pub fn spawn_bricks(
    mut commands: Commands,
    enemy_goal_query: Query<
        (&Transform, &physics::components::CuboidCollider),
        With<playfield::components::EnemyGoal>,
    >,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    asset_server: Res<AssetServer>,
    brick_assets: Res<Assets<brick::assets::BrickAsset>>,
    mut message_reader: MessageReader<messages::BrickSpawnMessage>,
) {
    let messages: Vec<&messages::BrickSpawnMessage> = message_reader.read().collect();
    for (goal_transform, goal_collider) in enemy_goal_query {
        // Level positions are relative to the center of the enemy goal,
        // pushed in front of it.
        let wall_depth = goal_collider.half_extents.z * 2.0;
        let origin = goal_transform.translation + Vec3::new(0.0, 0.0, wall_depth + 0.1);

        for placement in messages.iter() {
            let handle: Handle<brick::assets::BrickAsset> = asset_server.load(&placement.0.brick);
            let Some(asset) = brick_assets.get(&handle) else {
                error!("missing brick asset: {}", placement.0.brick);
                continue;
            };

            spawn_brick(
                &mut commands,
                &mut meshes,
                &mut materials,
                &asset_server,
                origin + placement.0.position,
                placement.0.size.truncate(),
                asset.clone(),
            );
        }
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

pub fn initialize_ricochet_effect(
    mut ball_query: Query<
        (&Transform, &physics::components::SphereCollider),
        Without<brick::components::Brick>,
    >,
    brick_query: Query<&brick::components::RicochetEffectConfig, With<brick::components::Brick>>,
    paddle_query: Query<&Transform, PaddleQueryFilter>,
    mut collision_messages: MessageReader<physics::messages::CollisionMessage>,
    mut commands: Commands,
    time: Res<Time>,
) {
    for message in collision_messages.read() {
        let ball_result = ball_query.get_mut(message.a);
        let brick_result = brick_query.get(message.b);
        let combined =
            ball_result.and_then(|non_brick| brick_result.map(|brick| (non_brick, brick)));

        if let Ok(((ball_transform, bounding_sphere), ricochet_effect)) = combined {
            let (start, end) = match ricochet_effect.definition.driver {
                brick::assets::EffectDriver::Time { duration_seconds } => {
                    let start = time.elapsed_secs();
                    let end = time.elapsed_secs() + duration_seconds;
                    (start, end)
                }
                brick::assets::EffectDriver::DistanceToPlayer => {
                    let start = ball_transform.translation.z;
                    let paddle_transform = paddle_query
                        .iter()
                        .next()
                        .expect("No player, cannot use DistanceToPlayer driver");
                    let ball_radius = bounding_sphere.radius;
                    // ball travels from start toward the paddle's center; it will
                    // actually stop at the paddle's surface, short by contact_offset
                    // Since balls can move fast the contact offset should include
                    // additional buffer since in a tick the ball position could already
                    // be reflected by the paddle.
                    let contact_offset = ball_radius + PLAYER_POSITION_OFFSET;
                    let raw_end = paddle_transform.translation.z;
                    let direction = (raw_end - start).signum();
                    let end = raw_end - direction * contact_offset;
                    (start, end)
                }
            };
            let definition = ricochet_effect.definition.clone();
            match definition.attribute {
                brick::assets::RicochetEffectAttribute::Speed(scalar_curve) => {
                    let effect =
                        brick::components::RicochetSpeedEffect(brick::components::RicochetEffect {
                            driver: definition.driver,
                            start,
                            end,
                            key_frames: scalar_curve.key_frames,
                        });
                    commands.entity(message.a).insert(effect);
                }
                brick::assets::RicochetEffectAttribute::Curve(vec2_curve) => {
                    let effect =
                        brick::components::RicochetCurveEffect(brick::components::RicochetEffect {
                            driver: definition.driver,
                            start,
                            end,
                            key_frames: vec2_curve.key_frames,
                        });
                    commands.entity(message.a).insert(effect);
                }
                brick::assets::RicochetEffectAttribute::Size(scalar_curve) => {
                    let effect =
                        brick::components::RicochetSizeEffect(brick::components::RicochetEffect {
                            driver: definition.driver,
                            start,
                            end,
                            key_frames: scalar_curve.key_frames,
                        });
                    commands.entity(message.a).insert(effect);
                }
            }
        }
    }
}

fn driver_current_value(
    driver: &brick::assets::EffectDriver,
    transform: &Transform,
    time: &Time,
) -> f32 {
    match driver {
        brick::assets::EffectDriver::Time { .. } => time.elapsed_secs(),
        brick::assets::EffectDriver::DistanceToPlayer => transform.translation.z,
    }
}

/// Samples a ricochet effect's current value, handling lifecycle (removal on
/// completion or missing keyframes) via `commands`. Returns `None` when there's
/// nothing to apply this frame (not started yet, or just removed).
fn sample_ricochet_effect<T, V>(
    commands: &mut Commands,
    entity: Entity,
    transform: &Transform,
    time: &Time,
    effect: &brick::components::RicochetEffect<V>,
) -> Option<V>
where
    T: Component,
    V: key_frames::Lerp + Copy,
{
    let current = driver_current_value(&effect.driver, transform, time);
    let t = (current - effect.start) / (effect.end - effect.start);

    match key_frames::sample_key_frames::<V>(&effect.key_frames, t) {
        Err(key_frames::SampleKeyFramesError::NotStarted) => None,
        Err(key_frames::SampleKeyFramesError::NoKeyFrames) => {
            warn!("No keyframes given, skipping and removing effect");
            commands.entity(entity).remove::<T>();
            None
        }
        Ok(key_frames::SampleKeyFrameValue::InProgress(v)) => Some(v),
        Ok(key_frames::SampleKeyFrameValue::Complete(v)) => {
            commands.entity(entity).remove::<T>();
            Some(v)
        }
    }
}

pub fn update_speed_effect(
    query: Query<(
        Entity,
        &Transform,
        &mut physics::components::Velocity,
        &brick::components::RicochetSpeedEffect,
    )>,
    mut commands: Commands,
    time: Res<Time>,
) {
    for (entity, transform, mut velocity, effect) in query {
        let Some(sampled) = sample_ricochet_effect::<brick::components::RicochetSpeedEffect, f32>(
            &mut commands,
            entity,
            transform,
            &time,
            &effect.0,
        ) else {
            continue;
        };

        if velocity.0.length_squared() > 0.0 {
            velocity.0 = velocity.0.normalize() * sampled;
        } else {
            velocity.0 = Vec3::new(0.0, 0.0, sampled);
        }
    }
}

pub fn update_curve_effect(
    query: Query<(
        Entity,
        &Transform,
        &mut physics::components::Curve,
        &brick::components::RicochetCurveEffect,
    )>,
    mut commands: Commands,
    time: Res<Time>,
) {
    for (entity, transform, mut curve, effect) in query {
        let Some(sampled) = sample_ricochet_effect::<brick::components::RicochetCurveEffect, Vec2>(
            &mut commands,
            entity,
            transform,
            &time,
            &effect.0,
        ) else {
            continue;
        };

        curve.0 = sampled;
    }
}

pub fn update_size_effect(
    query: Query<(
        Entity,
        &mut Transform,
        &mut physics::components::SphereCollider,
        &brick::components::RicochetSizeEffect,
    )>,
    mut commands: Commands,
    time: Res<Time>,
) {
    for (entity, mut transform, mut bounding_sphere, effect) in query {
        let Some(sampled) = sample_ricochet_effect::<brick::components::RicochetSizeEffect, f32>(
            &mut commands,
            entity,
            &transform,
            &time,
            &effect.0,
        ) else {
            continue;
        };

        transform.scale = Vec3::ONE * sampled;
        bounding_sphere.radius = sampled / 2.0;
    }
}

pub fn animate_light_fx(
    query: Query<(
        &brick::components::LightFX,
        &MeshMaterial3d<StandardMaterial>,
    )>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    time: Res<Time>,
) {
    for (border_effect, material_handle) in &query {
        let t = time.elapsed_secs();

        let (pulse, [r, g, b]) = match &border_effect.0.effect_type {
            brick::assets::LightFXType::Pulse { speed, color } => {
                ((t * speed).sin() * 0.5 + 0.5, *color)
            }
            brick::assets::LightFXType::Wave { speed, color } => {
                ((t * speed).sin() * 0.5 + 0.5, *color)
            }
            brick::assets::LightFXType::Strobe { speed, color } => {
                (((t * speed).sin() * 0.5 + 0.5).powf(8.0), *color)
            }
            brick::assets::LightFXType::Interference {
                freq1,
                freq2,
                color,
            } => (((t * freq1).sin() * (t * freq2).sin()) * 0.5 + 0.5, *color),
        };

        if let Some(mut mat) = materials.get_mut(material_handle) {
            mat.emissive = LinearRgba::rgb(
                r * pulse * border_effect.0.intensity,
                g * pulse * border_effect.0.intensity,
                b * pulse * border_effect.0.intensity,
            );
        }
    }
}
