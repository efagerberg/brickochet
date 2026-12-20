use bevy::prelude::*;

use crate::{
    gameplay::{brick, brick::key_frames, paddle, player},
    physics,
};

type PaddleQueryFilter = (
    With<paddle::components::Paddle>,
    With<player::components::Player>,
);

const PLAYER_POSITION_OFFSET: f32 = 0.2;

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
