//! A module for determining when objects collide using continuous collision detection.
//!
//! For an interactive demo, open docs/collision_detection.html in a browser.
use bevy::prelude::*;

#[derive(Copy, Clone, Debug, PartialEq, Default)]
pub struct PlaneBodyData {
    pub position: Vec3,
    pub velocity: Vec3,
    pub normal: Vec3,
    pub half_extents: Vec2,
}

#[derive(Copy, Clone, Debug, PartialEq, Default)]
pub struct AabbBodyData {
    pub position: Vec3,
    pub velocity: Vec3,
    pub half_extents: Vec3,
}

/// Result of a swept collision test.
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

/// Sweeps an axis-aligned box against another.
///
/// Returns `None` if there is no relative motion, even when overlapping.
pub fn sweep_aabb_aabb(a: AabbBodyData, b: AabbBodyData, dt: f32) -> Option<SweepCollision> {
    // Work relative to the fixed box, which then sits still at the origin.
    let relative_motion = (a.velocity - b.velocity) * dt;
    // No relative motion, means no collision
    if relative_motion.abs().max_element() < f32::EPSILON {
        return None;
    }

    let expanded_half = b.half_extents + a.half_extents;
    // Already overlapping?
    let start = a.position - b.position;
    if start.abs().cmple(expanded_half).all() {
        let face_clearance = expanded_half - start.abs();
        let nearest_face_axis =
            (0..3).min_by(|&i, &j| face_clearance[i].total_cmp(&face_clearance[j]))?;

        let mut normal = Vec3::ZERO;
        let coordinate = start[nearest_face_axis];

        normal[nearest_face_axis] = if coordinate != 0.0 {
            coordinate.signum()
        } else {
            let motion = relative_motion[nearest_face_axis];
            if motion != 0.0 { -motion.signum() } else { 1.0 }
        };

        return Some(SweepCollision {
            t: 0.0,
            normal,
            center_at_impact: a.position,
        });
    }

    // Sweep the moving box's center against the expanded fixed box.
    let (t, hit_axis) = ray_box(start, relative_motion, expanded_half)?;

    if t > 1.0 {
        return None;
    }

    let mut normal = Vec3::ZERO;
    normal[hit_axis] = -relative_motion[hit_axis].signum();

    Some(SweepCollision {
        t,
        normal,
        center_at_impact: a.position + a.velocity * dt * t,
    })
}

/// Sweeps an axis-aligned box against a one-sided, axis-aligned bounded plane.
///
/// Returns `None` if there is no relative motion, even when overlapping.
pub fn sweep_aabb_plane(a: AabbBodyData, b: PlaneBodyData, dt: f32) -> Option<SweepCollision> {
    if b.normal == Vec3::ZERO {
        return None;
    }

    let distance_from_front = (a.position - b.position).dot(b.normal);
    let box_reach = a.half_extents.dot(b.normal.abs());
    if distance_from_front < -box_reach {
        return None; // fully behind the plane
    }

    let relative_motion = (a.velocity - b.velocity) * dt;
    let not_approaching = relative_motion.dot(b.normal) >= 0.0;
    if not_approaching {
        return None; // moving away or parallel, so it can't hit the front face
    }

    let abs_normal = b.normal.abs();
    let size = b.half_extents;

    // Represent the bounded plane as a zero-thickness AABB.
    let plane_half_extents = if abs_normal.x >= abs_normal.y && abs_normal.x >= abs_normal.z {
        Vec3::new(0.0, size.x, size.y)
    } else if abs_normal.y >= abs_normal.z {
        Vec3::new(size.x, 0.0, size.y)
    } else {
        Vec3::new(size.x, size.y, 0.0)
    };

    let mut collision = sweep_aabb_aabb(
        a,
        AabbBodyData {
            position: b.position,
            velocity: b.velocity,
            half_extents: plane_half_extents,
        },
        dt,
    )?;

    collision.normal = b.normal;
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
