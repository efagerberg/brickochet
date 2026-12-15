use bevy::prelude::*;

/// Result of a swept sphere-vs-AABB test.
#[derive(Copy, Clone, Debug, PartialEq, Default)]
pub struct SweepHit {
    /// Fraction of this frame's motion (0.0..=1.0) at which contact occurs.
    /// Clamped to 0.0 if the sphere was already overlapping the box at the
    /// start of the frame (see `t_hit` below).
    pub t: f32,
    pub normal: Vec3,
    /// World-space position of contact. Correct even when the box itself
    /// is moving (see step 3 below) — no further adjustment needed by
    /// callers.
    pub contact_point: Vec3,
}

pub fn sweep_sphere_aabb(
    sphere_position: Vec3,
    sphere_velocity: Vec3,
    dt: f32,
    sphere_radius: f32,
    aabb_position: Vec3,
    aabb_half_extents: Vec3,
    aabb_velocity: Vec3,
) -> Option<SweepHit> {
    // Minkowski trick: inflate the box by the sphere's radius on all
    // three axes, then reason about a point.
    let expanded_half = aabb_half_extents + sphere_radius;
    let min = aabb_position - expanded_half;
    let max = aabb_position + expanded_half;

    // Relative motion: reframe so the box is stationary.
    let motion = (sphere_velocity - aabb_velocity) * dt;

    let mut t_enter = f32::NEG_INFINITY;
    let mut t_exit = f32::INFINITY;
    let mut enter_axis = 0usize;

    for axis in 0..3 {
        let (t1, t2) =
            axis_slab_interval(sphere_position[axis], motion[axis], min[axis], max[axis])?;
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

    let t_hit = t_enter.max(0.0);

    let mut normal = Vec3::ZERO;
    if t_enter <= 0.0 {
        // Already overlapping at frame start. motion's sign is unreliable
        // here, particularly for grazing/shallow-angle contacts where the
        // normal-axis velocity component is small: sign noise on a
        // near-zero float can flip the reported normal frame to frame,
        // which is what produces a sphere jittering against a wall it's
        // sliding along instead of cleanly separating. Position relative
        // to the box is stable regardless of how small the approach
        // velocity is, so use that instead while overlapping.
        let diff = sphere_position[enter_axis] - aabb_position[enter_axis];
        let side = if diff == 0.0 {
            -motion[enter_axis].signum()
        } else {
            diff.signum()
        };
        normal[enter_axis] = side;
    } else {
        normal[enter_axis] = -motion[enter_axis].signum();
    }

    let relative_contact_point = sphere_position + motion * t_hit;
    let contact_point = relative_contact_point + aabb_velocity * dt * t_hit;

    Some(SweepHit {
        t: t_hit,
        normal,
        contact_point,
    })
}

pub fn sweep_sphere_plane(
    sphere_position: Vec3,
    sphere_velocity: Vec3,
    dt: f32,
    sphere_radius: f32,
    plane_position: Vec3,
    plane_velocity: Vec3,
    plane_normal: Vec3,
    plane_half_extents: Vec2,
) -> Option<SweepHit> {
    // Assumes plane_normal is axis-aligned and the plane doesn't rotate
    // during the sweep (a translating, non-rotating panel - a paddle).
    let normal_axis = if plane_normal.x.abs() >= plane_normal.y.abs()
        && plane_normal.x.abs() >= plane_normal.z.abs()
    {
        0
    } else if plane_normal.y.abs() >= plane_normal.z.abs() {
        1
    } else {
        2
    };
    let (tangent_a_axis, tangent_b_axis) = match normal_axis {
        0 => (1, 2),
        1 => (0, 2),
        _ => (0, 1),
    };

    let motion = (sphere_velocity - plane_velocity) * dt;

    // Unlike a box, a bounded plane has exactly one face - there's no
    // opposite side to hit instead - so the normal axis isn't "one of
    // three equal slabs," it's the thing that actually determines
    // contact time. Solve it alone, with the same interval primitive
    // the AABB uses, target interval [plane - radius, plane + radius]
    // matching the AABB's own Minkowski inflation.
    let normal_interval = axis_slab_interval(
        sphere_position[normal_axis],
        motion[normal_axis],
        plane_position[normal_axis] - sphere_radius,
        plane_position[normal_axis] + sphere_radius,
    )?;

    // The two tangent axes *are* ordinary slabs, exactly like an AABB's
    // - just two of them instead of three, since the plane contributes
    // no extent of its own along its normal. They don't compete to set
    // the contact time or the normal; they only gate whether the
    // crossing found above lands inside the paddle's radius-expanded
    // footprint.
    let tangent_a_interval = axis_slab_interval(
        sphere_position[tangent_a_axis],
        motion[tangent_a_axis],
        plane_position[tangent_a_axis] - (plane_half_extents.x + sphere_radius),
        plane_position[tangent_a_axis] + (plane_half_extents.x + sphere_radius),
    )?;
    let tangent_b_interval = axis_slab_interval(
        sphere_position[tangent_b_axis],
        motion[tangent_b_axis],
        plane_position[tangent_b_axis] - (plane_half_extents.y + sphere_radius),
        plane_position[tangent_b_axis] + (plane_half_extents.y + sphere_radius),
    )?;

    // Same max-of-entries, min-of-exits rule as the AABB case, but only
    // to pin down a single valid contact *time*. Which interval set
    // t_enter doesn't matter for the normal here - clipping the
    // paddle's tangential edge is still a hit against the paddle's one
    // face, not a hit against some other face the way a box's side
    // would be, so the normal below always comes from plane_normal,
    // never from whichever axis happened to enter last.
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

    let t_hit = t_enter.max(0.0);
    let relative_contact_point = sphere_position + motion * t_hit;
    let contact_point = relative_contact_point + plane_velocity * dt * t_hit;

    // Which side of the plane the sphere started on - needed only to
    // pick the normal's direction, since the crossing solve above is
    // symmetric and doesn't care which way the sphere approached from.
    // Position-based, same reasoning as the AABB's overlapping case
    // above: stays stable for shallow/grazing contacts where motion's
    // sign along the normal axis is too small to be a reliable signal.
    let side = (sphere_position - plane_position)
        .dot(plane_normal)
        .signum();
    let side = if side == 0.0 { 1.0 } else { side };

    Some(SweepHit {
        t: t_hit,
        normal: plane_normal * side,
        contact_point,
    })
}

/// Solves for the time interval `[t1, t2]` during which a point moving
/// via `start + d*t` lies within `[lo, hi]` on a single axis. This is
/// the shared primitive both sweep functions are built from: an AABB
/// intersects three of these (one per axis), a bounded plane intersects
/// one on its normal axis plus two on its tangent axes.
fn axis_slab_interval(start: f32, d: f32, lo: f32, hi: f32) -> Option<(f32, f32)> {
    if d.abs() < f32::EPSILON {
        return if start < lo || start > hi {
            None // no motion, and never inside this slab at all
        } else {
            Some((f32::NEG_INFINITY, f32::INFINITY)) // inside all frame; identity for intersection
        };
    }
    let inv_d = 1.0 / d;
    let (mut t1, mut t2) = ((lo - start) * inv_d, (hi - start) * inv_d);
    if t1 > t2 {
        std::mem::swap(&mut t1, &mut t2);
    }
    Some((t1, t2))
}
