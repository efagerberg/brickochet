use bevy::{ecs::entity, prelude::*};

use crate::physics;

/// Minimum gap enforced between a sphere and a surface it just collided
/// with, applied along the collision normal after resolving contact.
///
/// This exists so the *next* frame's sweep (`sweep_sphere_aabb`) starts
/// from a position that is unambiguously outside the surface rather than
/// exactly on it or numerically inside it — without this, float error can
/// put the sphere a hair on the wrong side of the boundary, which the
/// sweep's "already overlapping" path (t_enter <= 0) then has to recover
/// from every frame.
///
/// Chosen relative to world units, not sphere radius or velocity — if
/// world units are small (sub-1.0 scale) or velocities are very high,
/// this may need to grow; too small and it stops being effective against
/// float noise, too large and it becomes a visible pop at contact.
pub const COLLISION_SEPARATION_EPSILON: f32 = 1e-4;

pub fn apply_velocity(
    time: Res<Time>,
    query: Query<(Entity, &mut Transform, &physics::components::Velocity)>,
    mut messages: MessageReader<physics::messages::CollisionMessage>,
) {
    // Invariant: `detect_collisions` writes at most one message per sphere
    // entity (it already picks the earliest collision). If that ever changes,
    // this map will silently keep only the last message written for a
    // given entity, worth revisiting this data structure if you add
    // multi-contact resolution per frame.
    let mut entity_to_message: entity::EntityHashMap<&physics::messages::CollisionMessage> =
        entity::EntityHashMap::new();
    for message in messages.read() {
        entity_to_message
            .entry(message.a)
            .and_modify(|existing| {
                if message.collision.t < existing.collision.t {
                    *existing = message
                }
            })
            .or_insert(message);
    }

    let delta_secs = time.delta_secs();
    for (entity, mut transform, velocity) in query {
        if let Some(message) = entity_to_message.remove(&entity) {
            let remaining_secs = (1.0 - message.collision.t) * delta_secs;
            transform.translation = message.collision.center_at_impact
                + message.collision.normal * COLLISION_SEPARATION_EPSILON
                + velocity.0 * remaining_secs;
        } else {
            transform.translation += velocity.0 * delta_secs;
        }
    }
}

pub fn apply_curve_spin(
    time: Res<Time>,
    query: Query<(&physics::components::Curve, &mut Transform)>,
) {
    let delta_secs = time.delta_secs();
    for (curve, mut transform) in query {
        // Spin axis is perpendicular to the curve direction
        // e.g. curving left/right = spinning around Z, curving up/down = spinning around X
        let spin_axis = Vec3::new(curve.0.y, -curve.0.x, 0.0).normalize_or_zero();
        let spin_rate = curve.0.length(); // stronger curve = faster spin

        if spin_rate > 0.0 {
            transform.rotate(Quat::from_axis_angle(spin_axis, spin_rate * delta_secs));
        }
    }
}

pub fn add_curve_velocity(
    time: Res<Time>,
    query: Query<(
        &mut physics::components::Velocity,
        &physics::components::Curve,
    )>,
) {
    let delta_secs = time.delta_secs();
    for (mut velocity, curve) in query {
        velocity.0.x += curve.0.x * delta_secs;
        velocity.0.y += curve.0.y * delta_secs;
    }
}

pub fn detect_collisions(
    spheres: Query<
        (
            Entity,
            &Transform,
            &physics::components::SphereCollider,
            &physics::components::Velocity,
        ),
        With<physics::components::DynamicBody>,
    >,
    cuboids: Query<(
        Entity,
        &Transform,
        &physics::components::CuboidCollider,
        Option<&physics::components::Velocity>,
    )>,
    planes: Query<(
        Entity,
        &Transform,
        &physics::components::PlaneCollider,
        Option<&physics::components::Velocity>,
    )>,
    time: Res<Time>,
    mut messages: MessageWriter<physics::messages::CollisionMessage>,
) {
    for (a_entity, a_transform, a_collider, a_velocity) in spheres.iter() {
        let mut earliest: Option<(Entity, physics::collision_detection::SweepCollision)> = None;
        // Approximate sphere as aabb for now. Seems to work fine enough
        let sphere_as_aabb = physics::collision_detection::AabbBodyData {
            position: a_transform.translation,
            velocity: a_velocity.0,
            half_extents: Vec3::splat(a_collider.radius),
        };

        let dt = time.delta_secs();

        for (b_entity, b_transform, b_collider, b_velocity) in cuboids.iter() {
            let aabb_body_data = physics::collision_detection::AabbBodyData {
                position: b_transform.translation,
                velocity: b_velocity.map(|v| v.0).unwrap_or(Vec3::ZERO),
                half_extents: b_collider.half_extents,
            };

            match physics::collision_detection::sweep_aabb_aabb(sphere_as_aabb, aabb_body_data, dt)
            {
                Some(collision)
                    if earliest
                        .as_ref()
                        .map(|(_, p)| collision.t < p.t)
                        .unwrap_or(true) =>
                {
                    earliest = Some((b_entity, collision));
                }
                _ => (),
            }
        }
        for (b_entity, b_transform, b_collider, b_velocity) in planes.iter() {
            let b_velocity_or_default = b_velocity.map(|v| v.0).unwrap_or(Vec3::ZERO);
            let plane_body_data = physics::collision_detection::PlaneBodyData {
                position: b_transform.translation,
                velocity: b_velocity_or_default,
                half_extents: b_collider.half_extents,
                normal: b_collider.normal,
            };
            if let Some(collision) = physics::collision_detection::sweep_aabb_plane(
                sphere_as_aabb,
                plane_body_data,
                time.delta_secs(),
            ) && earliest
                .as_ref()
                .map(|(_, p)| collision.t < p.t)
                .unwrap_or(true)
            {
                earliest = Some((b_entity, collision));
            }
        }

        if let Some((b_entity, collision)) = earliest {
            messages.write(physics::messages::CollisionMessage {
                a: a_entity,
                b: b_entity,
                collision,
            });
        }
    }
}

pub fn resolve_collisions(
    mut messages: MessageReader<physics::messages::CollisionMessage>,
    mut sphere_query: Query<
        &mut physics::components::Velocity,
        (
            With<physics::components::SphereCollider>,
            With<physics::components::DynamicBody>,
        ),
    >,
) {
    let mut collisions_per_sphere: entity::EntityHashMap<
        Vec<&physics::messages::CollisionMessage>,
    > = entity::EntityHashMap::new();
    for message in messages.read() {
        collisions_per_sphere
            .entry(message.a)
            .or_default()
            .push(message);
    }

    for (sphere_entity, collisions) in collisions_per_sphere {
        if let Ok(mut velocity) = sphere_query.get_mut(sphere_entity) {
            for message in collisions {
                // Only reflect the velocity if the ball is actually moving
                // *into* the surface. Without this check, a ball that's
                // already separating (e.g. after being resolved against a
                // different contact this same frame) gets its velocity
                // flipped right back toward the wall, which is what was
                // producing the stick-then-escape jitter.
                //
                // Threshold is a small negative epsilon rather than exact
                // 0.0: right at a grazing contact, approach_speed can sit
                // extremely close to zero and flip sign frame to frame
                // from ordinary float noise. Comparing against -epsilon
                // instead of 0.0 means a near-zero approach speed
                // consistently reads as "not closing" rather than
                // flip-flopping across the exact-zero boundary. Matches
                // the same COLLISION_SEPARATION_EPSILON scale used for
                // positional push-out.
                let approach_speed = velocity.0.dot(message.collision.normal);
                if approach_speed < -physics::systems::COLLISION_SEPARATION_EPSILON {
                    velocity.0 = velocity.0.reflect(message.collision.normal);
                }
            }
        }
    }
}
