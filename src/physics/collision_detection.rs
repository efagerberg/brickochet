//| A module for determing when objects collide using continuous collision detection.
//!
//! Supplemental resources:
//! - [Minkowski addition](https://en.wikipedia.org/wiki/Minkowski_addition)
//!   — the geometric operation behind expanding a collider by another shape.
//! - [Slab method](https://en.wikipedia.org/wiki/Slab_method)
//!   — finding a moving point's entry and exit times for each AABB axis,
//!   then intersecting those time intervals.
//!
//! Note: This implementation expands each AABB half-extent by the sphere's radius.
//! That produces a larger AABB, not the exact Minkowski sum of a box and a
//! sphere (which has rounded edges and corners). The approximation can
//! therefore report false-positive collision near corners. This approximation seems
//! good enough though.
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
/// The box is expanded by the sphere's radius (Minkowski trick), then the sphere's
/// center is swept through that expanded box using the slab method. Relative motion
/// makes the box stationary during the test. The expanded-box approximation
/// can report false positives near corners.
pub fn sweep_sphere_aabb(
    sphere_body_data: SphereBodyData,
    aabb_body_data: AABBBodyData,
    dt: f32,
) -> Option<SweepCollision> {
    let expanded_half = aabb_body_data.half_extents + sphere_body_data.radius;
    let min = aabb_body_data.position - expanded_half;
    let max = aabb_body_data.position + expanded_half;

    // Express the sphere's displacement relative to the moving box.
    let motion = (sphere_body_data.velocity - aabb_body_data.velocity) * dt;

    // Intersect the entry/exit intervals from the three axis slabs.
    let mut t_enter = f32::NEG_INFINITY;
    let mut t_exit = f32::INFINITY;
    let mut enter_axis = 0usize;

    for axis in 0..3 {
        let (t1, t2) = axis_slab_interval(
            sphere_body_data.position[axis],
            motion[axis],
            min[axis],
            max[axis],
        )?;
        if t1 > t_enter {
            t_enter = t1;
            enter_axis = axis;
        }
        t_exit = t_exit.min(t2);
        if t_enter > t_exit {
            return None;
        }
    }

    if t_enter.is_infinite() || t_enter > 1.0 || t_exit < 0.0 {
        return None;
    }

    let t_collision = t_enter.max(0.0);

    let mut normal = Vec3::ZERO;
    if t_enter <= 0.0 {
        // For an initial overlap, use relative position to choose the side.
        let diff = sphere_body_data.position[enter_axis] - aabb_body_data.position[enter_axis];
        let side = if diff == 0.0 {
            -motion[enter_axis].signum()
        } else {
            diff.signum()
        };
        normal[enter_axis] = side;
    } else {
        normal[enter_axis] = -motion[enter_axis].signum();
    }

    let relative_center = sphere_body_data.position + motion * t_collision;
    let center_at_impact = relative_center + aabb_body_data.velocity * dt * t_collision;

    Some(SweepCollision {
        t: t_collision,
        normal,
        center_at_impact,
    })
}

/// Sweeps a sphere against a translating, axis-aligned bounded plane.
///
/// The plane does not rotate during the sweep. Its normal axis determines
/// the candidate crossing time. Its two tangent axes check whether that
/// crossing falls within the radius-expanded rectangular bounds. This
/// expansion can report false positives near the bounds' corners.
pub fn sweep_sphere_plane(
    sphere_body_data: SphereBodyData,
    plane_body_data: PlaneBodyData,
    dt: f32,
) -> Option<SweepCollision> {
    let normal_axis = if plane_body_data.normal.x.abs() >= plane_body_data.normal.y.abs()
        && plane_body_data.normal.x.abs() >= plane_body_data.normal.z.abs()
    {
        0
    } else if plane_body_data.normal.y.abs() >= plane_body_data.normal.z.abs() {
        1
    } else {
        2
    };
    let (tangent_a_axis, tangent_b_axis) = match normal_axis {
        0 => (1, 2),
        1 => (0, 2),
        _ => (0, 1),
    };

    let motion = (sphere_body_data.velocity - plane_body_data.velocity) * dt;

    // Find when the sphere's center crosses the radius-expanded plane.
    let normal_interval = axis_slab_interval(
        sphere_body_data.position[normal_axis],
        motion[normal_axis],
        plane_body_data.position[normal_axis] - sphere_body_data.radius,
        plane_body_data.position[normal_axis] + sphere_body_data.radius,
    )?;

    let tangent_a_interval = axis_slab_interval(
        sphere_body_data.position[tangent_a_axis],
        motion[tangent_a_axis],
        plane_body_data.position[tangent_a_axis]
            - (plane_body_data.half_extents.x + sphere_body_data.radius),
        plane_body_data.position[tangent_a_axis]
            + (plane_body_data.half_extents.x + sphere_body_data.radius),
    )?;
    let tangent_b_interval = axis_slab_interval(
        sphere_body_data.position[tangent_b_axis],
        motion[tangent_b_axis],
        plane_body_data.position[tangent_b_axis]
            - (plane_body_data.half_extents.y + sphere_body_data.radius),
        plane_body_data.position[tangent_b_axis]
            + (plane_body_data.half_extents.y + sphere_body_data.radius),
    )?;

    let t_enter = normal_interval
        .0
        .max(tangent_a_interval.0)
        .max(tangent_b_interval.0);
    let t_exit = normal_interval
        .1
        .min(tangent_a_interval.1)
        .min(tangent_b_interval.1);

    if t_enter > t_exit {
        return None;
    }
    // All three axes were motionless-but-already-inside: no directed
    // entry to report (mirrors sweep_sphere_aabb's identical check).
    if t_enter.is_infinite() {
        return None;
    }
    if t_enter > 1.0 || t_exit < 0.0 {
        return None;
    }

    let t_collision = t_enter.max(0.0);
    let relative_contact_point = sphere_body_data.position + motion * t_collision;
    let center_at_impact = relative_contact_point + plane_body_data.velocity * dt * t_collision;

    // // Choose the plane's outward-facing side from the sphere's start position.
    let side = (sphere_body_data.position - plane_body_data.position)
        .dot(plane_body_data.normal)
        .signum();
    let side = if side == 0.0 { 1.0 } else { side };

    Some(SweepCollision {
        t: t_collision,
        normal: plane_body_data.normal * side,
        center_at_impact,
    })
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
