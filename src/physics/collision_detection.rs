//! A module for determining when objects collide using continuous collision detection.
//!
//! For an interactive demo, open docs/collision_detection.html in a browser.
use bevy::prelude::*;

#[derive(Copy, Clone, Debug, PartialEq, Default)]
pub struct SphereBodyData {
    pub position: Vec3,
    pub velocity: Vec3,
    pub radius: f32,
}

#[derive(Copy, Clone, Debug, PartialEq, Default)]
pub struct PlaneBodyData {
    pub position: Vec3,
    pub velocity: Vec3,
    pub normal: Vec3,
    pub half_extents: Vec2,
}

#[derive(Copy, Clone, Debug, PartialEq, Default)]
pub struct AABBBodyData {
    pub position: Vec3,
    pub velocity: Vec3,
    pub half_extents: Vec3,
}

/// Result of a swept sphere collision test.
///
/// `t` is the fraction of the frame's relative motion at impact, clamped
/// to `0.0` when the objects are already overlapping at the frame's start.
/// `center_at_impact` is the colliding objects's center in world space at that
/// time.
#[derive(Copy, Clone, Debug, PartialEq, Default)]
pub struct SweepCollision {
    pub t: f32,
    pub normal: Vec3,
    pub center_at_impact: Vec3,
}

/// Sweeps a sphere against a translating, axis-aligned box.
///
/// Returns `None` if there is no relative motion, even when overlapping.
pub fn sweep_sphere_aabb(
    sphere_body_data: SphereBodyData,
    aabb_body_data: AABBBodyData,
    dt: f32,
) -> Option<SweepCollision> {
    let aabb_half = aabb_body_data.half_extents;
    let radius = sphere_body_data.radius;
    let start = sphere_body_data.position - aabb_body_data.position;

    // Work relative to the box, which then sits still at the origin.
    let relative_velocity = (sphere_body_data.velocity - aabb_body_data.velocity) * dt;
    if relative_velocity.abs().max_element() < f32::EPSILON {
        return None;
    }

    // Already overlapping at the start of the frame?
    let offset = start - start.clamp(-aabb_half, aabb_half);
    let already_overlapping = offset.length_squared() <= radius * radius;
    if already_overlapping {
        let mut normal: Vec3 = offset.normalize_or_zero();
        // The center is inside the box: use the nearest face.
        if normal == Vec3::ZERO {
            let depth = aabb_half - start.abs();
            let axis = (0..3).min_by(|&a, &b| depth[a].total_cmp(&depth[b]))?;
            normal[axis] = if start[axis] == 0.0 {
                -relative_velocity[axis].signum()
            } else {
                start[axis].signum()
            };
        }
        return Some(SweepCollision {
            t: 0.0,
            normal,
            center_at_impact: sphere_body_data.position,
        });
    }

    let mut best_t = f32::INFINITY;
    let mut best_normal = Vec3::ZERO;

    // Flat faces: the box grown along one axis at a time.
    for grown in 0..3 {
        let mut grown_half = aabb_half;
        grown_half[grown] += radius;
        if let Some((t, axis)) = ray_box(start, relative_velocity, grown_half) {
            if t < best_t {
                best_t = t;
                best_normal = Vec3::ZERO;
                best_normal[axis] = -relative_velocity[axis].signum();
            }
        }
    }

    (best_t <= 1.0).then(|| SweepCollision {
        t: best_t,
        normal: best_normal,
        center_at_impact: sphere_body_data.position + sphere_body_data.velocity * dt * best_t,
    })
}

/// Sweeps a sphere against a translating, axis-aligned bounded plane.
///
/// Returns `None` if there is no relative motion, even when overlapping.
pub fn sweep_sphere_plane(
    sphere_body_data: SphereBodyData,
    plane_body_data: PlaneBodyData,
    dt: f32,
) -> Option<SweepCollision> {
    let normal = plane_body_data.normal.abs();
    let size = plane_body_data.half_extents;
    let half_extents = if normal.x >= normal.y && normal.x >= normal.z {
        Vec3::new(0.0, size.x, size.y)
    } else if normal.y >= normal.z {
        Vec3::new(size.x, 0.0, size.y)
    } else {
        Vec3::new(size.x, size.y, 0.0)
    };

    let mut collision = sweep_sphere_aabb(
        sphere_body_data,
        AABBBodyData {
            position: plane_body_data.position,
            velocity: plane_body_data.velocity,
            half_extents,
        },
        dt,
    )?;

    // Always report the face normal, even for a rim hit, so a paddle sends the
    // ball back instead of deflecting it sideways and letting it slip past.
    let offset = sphere_body_data.position - plane_body_data.position;
    let side = if offset.dot(plane_body_data.normal) < 0.0 {
        -1.0
    } else {
        1.0
    };
    collision.normal = plane_body_data.normal * side;

    Some(collision)
}

/// Returns the time interval when `start + d * t` lies within `[lo, hi]`.
///
/// For zero motion, the interval is unbounded if `start` is inside the slab,
/// and there is no collision if it is outside.
fn axis_slab_interval(start: f32, d: f32, lo: f32, hi: f32) -> Option<(f32, f32)> {
    if d.abs() < f32::EPSILON {
        return if start < lo || start > hi {
            None
        } else {
            Some((f32::NEG_INFINITY, f32::INFINITY))
        };
    }
    let inv_d = 1.0 / d;
    let (mut t1, mut t2) = ((lo - start) * inv_d, (hi - start) * inv_d);
    if t1 > t2 {
        std::mem::swap(&mut t1, &mut t2);
    }
    Some((t1, t2))
}

/// Entry time and entry axis of `start + motion * t` into a box at the origin.
fn ray_box(start: Vec3, motion: Vec3, half: Vec3) -> Option<(f32, usize)> {
    let (mut enter, mut exit, mut enter_axis) = (f32::NEG_INFINITY, f32::INFINITY, 0);
    for axis in 0..3 {
        let (t1, t2) = axis_slab_interval(start[axis], motion[axis], -half[axis], half[axis])?;
        if t1 > enter {
            enter = t1;
            enter_axis = axis;
        }
        exit = exit.min(t2);
    }
    (enter <= exit && enter >= 0.0).then_some((enter, enter_axis))
}
