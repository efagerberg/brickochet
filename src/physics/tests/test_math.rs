use bevy::prelude::*;
use test_case::test_case;

use crate::{physics::math, test_utils};

#[derive(Clone, Default)]
struct SweepSphereAabbCase {
    sphere_position: Vec3,
    sphere_velocity: Vec3,
    dt: f32,
    sphere_radius: f32,
    aabb_position: Vec3,
    aabb_half_extents: Vec3,
    aabb_velocity: Vec3,
    expected: Option<math::SweepHit>,
}

fn assert_sweep_hit_approx_eq(actual: math::SweepHit, expected: math::SweepHit) {
    test_utils::assertions::assert_floats_approx_eq(
        [
            actual.t,
            actual.normal.x,
            actual.normal.y,
            actual.normal.z,
            actual.sphere_center_at_impact.x,
            actual.sphere_center_at_impact.y,
            actual.sphere_center_at_impact.z,
        ],
        [
            expected.t,
            expected.normal.x,
            expected.normal.y,
            expected.normal.z,
            expected.sphere_center_at_impact.x,
            expected.sphere_center_at_impact.y,
            expected.sphere_center_at_impact.z,
        ],
    );
}

#[test_case(
    SweepSphereAabbCase {
        sphere_position: Vec3::new(-5.0, 0.0, 0.0),
        sphere_velocity: Vec3::new(10.0, 0.0, 0.0),
        dt: 1.0,
        sphere_radius: 0.5,
        aabb_position: Vec3::ZERO,
        aabb_half_extents: Vec3::new(1.0, 1.0, 1.0),
        aabb_velocity: Vec3::ZERO,
        expected: Some(math::SweepHit {
            t: 0.35,
            normal: Vec3::new(-1.0, 0.0, 0.0),
            sphere_center_at_impact: Vec3::new(-1.5, 0.0, 0.0),
        }),
    }; "straight-line hit on the x face, single dominant axis"
)]
#[test_case(
    SweepSphereAabbCase {
        sphere_position: Vec3::new(-2.0, -2.0, 0.0),
        sphere_velocity: Vec3::new(4.0, 3.0, 0.0),
        dt: 1.0,
        sphere_radius: 0.0,
        aabb_position: Vec3::ZERO,
        aabb_half_extents: Vec3::new(1.0, 1.0, 1.0),
        aabb_velocity: Vec3::ZERO,
        expected: Some(math::SweepHit {
            t: 1.0 / 3.0,
            normal: Vec3::new(0.0, -1.0, 0.0),
            sphere_center_at_impact: Vec3::new(-2.0 / 3.0, -1.0, 0.0),
        }),
    }; "diagonal hit where y-slab entry is later than x-slab entry, so y wins"
)]
#[test_case(
    SweepSphereAabbCase {
        sphere_position: Vec3::new(-5.0, 5.0, 0.0),
        sphere_velocity: Vec3::new(10.0, 0.0, 0.0),
        dt: 1.0,
        sphere_radius: 0.5,
        aabb_position: Vec3::ZERO,
        aabb_half_extents: Vec3::new(1.0, 1.0, 1.0),
        aabb_velocity: Vec3::ZERO,
        expected: None,
    }; "no collision - path stays entirely outside the y-slab"
)]
#[test_case(
    SweepSphereAabbCase {
        sphere_position: Vec3::new(5.0, 0.0, 0.0),
        sphere_velocity: Vec3::new(10.0, 0.0, 0.0),
        dt: 1.0,
        sphere_radius: 0.5,
        aabb_position: Vec3::ZERO,
        aabb_half_extents: Vec3::new(1.0, 1.0, 1.0),
        aabb_velocity: Vec3::ZERO,
        expected: None,
    }; "no collision - moving away, overlap interval is entirely before t=0"
)]
#[test_case(
    SweepSphereAabbCase {
        sphere_position: Vec3::ZERO,
        sphere_velocity: Vec3::new(5.0, 0.0, 0.0),
        dt: 1.0,
        sphere_radius: 0.1,
        aabb_position: Vec3::ZERO,
        aabb_half_extents: Vec3::new(1.0, 1.0, 1.0),
        aabb_velocity: Vec3::ZERO,
        expected: Some(math::SweepHit {
            t: 0.0,
            normal: Vec3::new(-1.0, 0.0, 0.0),
            sphere_center_at_impact: Vec3::ZERO,
        }),
    }; "regression: already overlapping at frame start reports an immediate hit at t=0, not a wrong-axis hit"
)]
#[test_case(
    SweepSphereAabbCase {
        sphere_position: Vec3::ZERO,
        sphere_velocity: Vec3::ZERO,
        dt: 1.0,
        sphere_radius: 0.1,
        aabb_position: Vec3::ZERO,
        aabb_half_extents: Vec3::new(1.0, 1.0, 1.0),
        aabb_velocity: Vec3::ZERO,
        expected: None,
    }; "stationary sphere already inside the box has no directed entry, so no hit is reported"
)]
#[test_case(
    SweepSphereAabbCase {
        sphere_position: Vec3::new(-10.0, 0.0, 0.0),
        sphere_velocity: Vec3::new(9.0, 0.0, 0.0),
        dt: 1.0,
        sphere_radius: 0.0,
        aabb_position: Vec3::ZERO,
        aabb_half_extents: Vec3::new(1.0, 1.0, 1.0),
        aabb_velocity: Vec3::ZERO,
        expected: Some(math::SweepHit {
            t: 1.0,
            normal: Vec3::new(-1.0, 0.0, 0.0),
            sphere_center_at_impact: Vec3::new(-1.0, 0.0, 0.0),
        }),
    }; "boundary: entry happens at exactly t=1.0, inclusive, still counts as a hit"
)]
#[test_case(
    SweepSphereAabbCase {
        sphere_position: Vec3::new(-10.0, 0.0, 0.0),
        sphere_velocity: Vec3::new(8.9, 0.0, 0.0),
        dt: 1.0,
        sphere_radius: 0.0,
        aabb_position: Vec3::ZERO,
        aabb_half_extents: Vec3::new(1.0, 1.0, 1.0),
        aabb_velocity: Vec3::ZERO,
        expected: None,
    }; "boundary: entry happens just after t=1.0, so this frame reports no hit"
)]
#[test_case(
    SweepSphereAabbCase {
        sphere_position: Vec3::new(-1.0, -6.0, 0.0),
        sphere_velocity: Vec3::new(10.0, 10.0, 0.0),
        dt: 1.0,
        sphere_radius: 0.0,
        aabb_position: Vec3::ZERO,
        aabb_half_extents: Vec3::new(1.0, 1.0, 1.0),
        aabb_velocity: Vec3::ZERO,
        expected: None,
    }; "no collision - x-slab and y-slab windows never overlap, mid-loop early-out"
)]
#[test_case(
    SweepSphereAabbCase {
        sphere_position: Vec3::new(-5.0, 0.0, 0.0),
        sphere_velocity: Vec3::new(5.0, 0.0, 0.0),
        dt: 1.0,
        sphere_radius: 0.5,
        aabb_position: Vec3::new(5.0, 0.0, 0.0),
        aabb_half_extents: Vec3::new(1.0, 1.0, 1.0),
        aabb_velocity: Vec3::new(-5.0, 0.0, 0.0),
        expected: Some(math::SweepHit {
            t: 0.85,
            normal: Vec3::new(-1.0, 0.0, 0.0),
            sphere_center_at_impact: Vec3::new(-0.75, 0.0, 0.0),
        }),
    }; "Moving sphere and aabb collision"
)]
// --- Regression cases for the position-based normal fix ---
//
// Below this point: cases specifically targeting the bug where, while
// already overlapping (t_enter <= 0), deriving the normal from
// motion[enter_axis].signum() could report a normal that contradicts
// the sphere's actual position relative to the box. This showed up in
// play as a sphere grazing a wall along a mostly-tangential path: the
// normal-axis velocity component was small enough that its sign was
// dominated by float noise from one frame to the next, so the reported
// normal flip-flopped and the sphere never cleanly separated.
#[test_case(
    SweepSphereAabbCase {
        // Sphere is embedded near the box's min-x face (position clearly
        // on the -x side) but its velocity is small and points further
        // in -x, i.e. it is actively separating, not approaching.
        sphere_position: Vec3::new(-1.05, 0.0, 0.0),
        sphere_velocity: Vec3::new(-0.01, 0.0, 0.0),
        dt: 1.0,
        sphere_radius: 0.1,
        aabb_position: Vec3::ZERO,
        aabb_half_extents: Vec3::new(1.0, 1.0, 1.0),
        aabb_velocity: Vec3::ZERO,
        expected: Some(math::SweepHit {
            t: 0.0,
            // The old motion-sign-based formula (-motion.x.signum()) would
            // report +1.0 here - pointing back INTO the box - because
            // motion.x is negative. That's backwards: the sphere is
            // sitting on the box's -x side and moving further away, so
            // the correct outward normal is -1.0, matching its position.
            normal: Vec3::new(-1.0, 0.0, 0.0),
            sphere_center_at_impact: Vec3::new(-1.05, 0.0, 0.0),
        }),
    }; "regression: already overlapping with separating motion reports the position-derived normal, not a sign-flipped one"
)]
#[test_case(
    SweepSphereAabbCase {
        // Same overlapping regime, but this time motion points further
        // INTO the box on the entered axis. Position-based and
        // motion-based normals happen to agree here - included to confirm
        // the fix doesn't change behavior for the case it isn't targeting.
        sphere_position: Vec3::new(-1.05, 0.0, 0.0),
        sphere_velocity: Vec3::new(-3.0, 0.0, 0.0),
        dt: 1.0,
        sphere_radius: 0.1,
        aabb_position: Vec3::ZERO,
        aabb_half_extents: Vec3::new(1.0, 1.0, 1.0),
        aabb_velocity: Vec3::ZERO,
        expected: Some(math::SweepHit {
            t: 0.0,
            normal: Vec3::new(-1.0, 0.0, 0.0),
            sphere_center_at_impact: Vec3::new(-1.05, 0.0, 0.0),
        }),
    }; "already overlapping with motion still pressing into the same face - position and motion agree"
)]
#[test_case(
    SweepSphereAabbCase {
        // Sphere sits exactly at the box's center on the entered axis, so
        // position carries no side information (side == 0.0) and the
        // computation must fall back to the motion-sign formula.
        sphere_position: Vec3::ZERO,
        sphere_velocity: Vec3::new(-3.0, 0.0, 0.0),
        dt: 1.0,
        sphere_radius: 0.1,
        aabb_position: Vec3::ZERO,
        aabb_half_extents: Vec3::new(1.0, 1.0, 1.0),
        aabb_velocity: Vec3::ZERO,
        expected: Some(math::SweepHit {
            t: 0.0,
            // Falls back to -motion.x.signum() = -(-1.0) = 1.0, since
            // position gives no signal (start == aabb center on this axis).
            normal: Vec3::new(1.0, 0.0, 0.0),
            sphere_center_at_impact: Vec3::ZERO,
        }),
    }; "regression: position gives no side signal at the box's exact center, falls back to motion-based normal"
)]
fn test_sweep_sphere_aabb(case: SweepSphereAabbCase) {
    let actual = math::sweep_sphere_aabb(
        case.sphere_position,
        case.sphere_velocity,
        case.dt,
        case.sphere_radius,
        case.aabb_position,
        case.aabb_half_extents,
        case.aabb_velocity,
    );

    match (actual, case.expected) {
        (Some(actual), Some(expected)) => assert_sweep_hit_approx_eq(actual, expected),
        (None, None) => {}
        (actual, expected) => panic!("expected {expected:?}, got {actual:?} (Some/None mismatch)"),
    }
}

#[derive(Clone, Default)]
struct SweepSpherePlaneCase {
    sphere_position: Vec3,
    sphere_velocity: Vec3,
    dt: f32,
    sphere_radius: f32,
    plane_position: Vec3,
    plane_velocity: Vec3,
    plane_normal: Vec3,
    plane_half_extents: Vec2,
    expected: Option<math::SweepHit>,
}

#[test_case(
    SweepSpherePlaneCase {
        sphere_position: Vec3::new(0.0, 0.0, -5.0),
        sphere_velocity: Vec3::new(0.0, 0.0, 10.0),
        dt: 1.0,
        sphere_radius: 0.5,
        plane_position: Vec3::ZERO,
        plane_velocity: Vec3::ZERO,
        plane_normal: Vec3::new(0.0, 0.0, 1.0),
        plane_half_extents: Vec2::new(2.0, 1.0),
        expected: Some(math::SweepHit {
            t: 0.45,
            normal: Vec3::new(0.0, 0.0, -1.0),
            sphere_center_at_impact: Vec3::new(0.0, 0.0, -0.5),
        }),
    }; "straight-on hit on the plane's face, approaching from the -z side"
)]
#[test_case(
    SweepSpherePlaneCase {
        sphere_position: Vec3::new(1.5, 0.5, -5.0),
        sphere_velocity: Vec3::new(0.0, 0.0, 10.0),
        dt: 1.0,
        sphere_radius: 0.5,
        plane_position: Vec3::ZERO,
        plane_velocity: Vec3::ZERO,
        plane_normal: Vec3::new(0.0, 0.0, 1.0),
        plane_half_extents: Vec2::new(2.0, 1.0),
        expected: Some(math::SweepHit {
            t: 0.45,
            normal: Vec3::new(0.0, 0.0, -1.0),
            sphere_center_at_impact: Vec3::new(1.5, 0.5, -0.5),
        }),
    }; "hit offset from center but comfortably within the paddle's bounds"
)]
#[test_case(
    SweepSpherePlaneCase {
        sphere_position: Vec3::new(3.5, 0.0, -5.0),
        sphere_velocity: Vec3::new(0.0, 0.0, 10.0),
        dt: 1.0,
        sphere_radius: 0.5,
        plane_position: Vec3::ZERO,
        plane_velocity: Vec3::ZERO,
        plane_normal: Vec3::new(0.0, 0.0, 1.0),
        plane_half_extents: Vec2::new(2.0, 1.0),
        expected: None,
    }; "no collision - tangential position is well past the paddle's edge, even with radius expansion"
)]
#[test_case(
    SweepSpherePlaneCase {
        sphere_position: Vec3::new(0.0, 0.0, -5.0),
        sphere_velocity: Vec3::new(0.0, 0.0, 3.0),
        dt: 1.0,
        sphere_radius: 0.5,
        plane_position: Vec3::ZERO,
        plane_velocity: Vec3::ZERO,
        plane_normal: Vec3::new(0.0, 0.0, 1.0),
        plane_half_extents: Vec2::new(2.0, 1.0),
        expected: None,
    }; "no collision - normal-axis approach doesn't reach the plane within this frame"
)]
#[test_case(
    SweepSpherePlaneCase {
        sphere_position: Vec3::ZERO,
        sphere_velocity: Vec3::new(0.0, 0.0, 5.0),
        dt: 1.0,
        sphere_radius: 0.5,
        plane_position: Vec3::ZERO,
        plane_velocity: Vec3::ZERO,
        plane_normal: Vec3::new(0.0, 0.0, 1.0),
        plane_half_extents: Vec2::new(2.0, 1.0),
        expected: Some(math::SweepHit {
            t: 0.0,
            // Sphere sits exactly on the plane, so the offset dot product
            // is exactly zero and `side` has no signal - documents the
            // existing tie-break choice (defaults to the positive-normal
            // side) rather than testing a load-bearing behavior.
            normal: Vec3::new(0.0, 0.0, 1.0),
            sphere_center_at_impact: Vec3::ZERO,
        }),
    }; "regression: already overlapping the plane at frame start reports an immediate hit at t=0"
)]
#[test_case(
    SweepSpherePlaneCase {
        sphere_position: Vec3::new(0.0, 0.0, -6.0),
        sphere_velocity: Vec3::new(0.0, 0.0, 5.5),
        dt: 1.0,
        sphere_radius: 0.5,
        plane_position: Vec3::ZERO,
        plane_velocity: Vec3::ZERO,
        plane_normal: Vec3::new(0.0, 0.0, 1.0),
        plane_half_extents: Vec2::new(2.0, 1.0),
        expected: Some(math::SweepHit {
            t: 1.0,
            normal: Vec3::new(0.0, 0.0, -1.0),
            sphere_center_at_impact: Vec3::new(0.0, 0.0, -0.5),
        }),
    }; "boundary: entry happens at exactly t=1.0, inclusive, still counts as a hit"
)]
#[test_case(
    SweepSpherePlaneCase {
        sphere_position: Vec3::new(0.0, 0.0, -6.0),
        sphere_velocity: Vec3::new(0.0, 0.0, 5.4),
        dt: 1.0,
        sphere_radius: 0.5,
        plane_position: Vec3::ZERO,
        plane_velocity: Vec3::ZERO,
        plane_normal: Vec3::new(0.0, 0.0, 1.0),
        plane_half_extents: Vec2::new(2.0, 1.0),
        expected: None,
    }; "boundary: entry happens just after t=1.0, so this frame reports no hit"
)]
#[test_case(
    SweepSpherePlaneCase {
        sphere_position: Vec3::ZERO,
        sphere_velocity: Vec3::ZERO,
        dt: 1.0,
        sphere_radius: 0.5,
        plane_position: Vec3::ZERO,
        plane_velocity: Vec3::ZERO,
        plane_normal: Vec3::new(0.0, 0.0, 1.0),
        plane_half_extents: Vec2::new(2.0, 1.0),
        expected: None,
    }; "stationary sphere already touching the plane has no directed entry, so no hit is reported"
)]
#[test_case(
    SweepSpherePlaneCase {
        sphere_position: Vec3::new(0.0, 0.0, -5.0),
        sphere_velocity: Vec3::ZERO,
        dt: 1.0,
        sphere_radius: 0.5,
        plane_position: Vec3::new(0.0, 0.0, 5.0),
        plane_velocity: Vec3::new(0.0, 0.0, -10.0),
        plane_normal: Vec3::new(0.0, 0.0, 1.0),
        plane_half_extents: Vec2::new(2.0, 1.0),
        expected: Some(math::SweepHit {
            t: 0.95,
            normal: Vec3::new(0.0, 0.0, -1.0),
            // Sphere itself never moves (velocity is zero) - the plane
            // moves to meet it - so the contact point (the sphere's
            // center at impact) is just the sphere's original position.
            // This is the case the aabb_velocity/dt/t_hit correction
            // term exists for: getting this right even though the
            // "other" collider is the one doing all the moving.
            sphere_center_at_impact: Vec3::new(0.0, 0.0, -5.0),
        }),
    }; "moving plane meets a stationary sphere - contact point still correct in world space"
)]
#[test_case(
    SweepSpherePlaneCase {
        sphere_position: Vec3::new(2.3, 0.0, -5.0),
        sphere_velocity: Vec3::new(0.0, 0.0, 10.0),
        dt: 1.0,
        sphere_radius: 0.5,
        plane_position: Vec3::ZERO,
        plane_velocity: Vec3::ZERO,
        plane_normal: Vec3::new(0.0, 0.0, 1.0),
        plane_half_extents: Vec2::new(2.0, 1.0),
        expected: Some(math::SweepHit {
            t: 0.45,
            normal: Vec3::new(0.0, 0.0, -1.0),
            sphere_center_at_impact: Vec3::new(2.3, 0.0, -0.5),
        }),
    }; "regression: sphere's center sits past the raw edge (2.3 > 2.0) but within the radius-expanded bound (2.3 < 2.5) - this is the tunneling bug's original fix"
)]
#[test_case(
    SweepSpherePlaneCase {
        sphere_position: Vec3::new(2.6, 0.0, -5.0),
        sphere_velocity: Vec3::new(0.0, 0.0, 10.0),
        dt: 1.0,
        sphere_radius: 0.5,
        plane_position: Vec3::ZERO,
        plane_velocity: Vec3::ZERO,
        plane_normal: Vec3::new(0.0, 0.0, 1.0),
        plane_half_extents: Vec2::new(2.0, 1.0),
        expected: None,
    }; "no collision - even with radius expansion (2.5), the sphere's center at 2.6 is still past the edge"
)]
#[test_case(
    SweepSpherePlaneCase {
        sphere_position: Vec3::new(-5.0, 0.0, 0.0),
        sphere_velocity: Vec3::new(10.0, 0.0, 0.0),
        dt: 1.0,
        sphere_radius: 0.5,
        plane_position: Vec3::ZERO,
        plane_velocity: Vec3::ZERO,
        plane_normal: Vec3::new(1.0, 0.0, 0.0),
        plane_half_extents: Vec2::new(1.5, 3.0),
        expected: Some(math::SweepHit {
            t: 0.45,
            normal: Vec3::new(-1.0, 0.0, 0.0),
            sphere_center_at_impact: Vec3::new(-0.5, 0.0, 0.0),
        }),
    }; "plane facing +x instead of +z - tangent axes correctly resolve to y and z"
)]
fn test_sweep_sphere_plane(case: SweepSpherePlaneCase) {
    let actual = math::sweep_sphere_plane(
        case.sphere_position,
        case.sphere_velocity,
        case.dt,
        case.sphere_radius,
        case.plane_position,
        case.plane_velocity,
        case.plane_normal,
        case.plane_half_extents,
    );

    match (actual, case.expected) {
        (Some(actual), Some(expected)) => assert_sweep_hit_approx_eq(actual, expected),
        (None, None) => {}
        (actual, expected) => panic!("expected {expected:?}, got {actual:?} (Some/None mismatch)"),
    }
}
