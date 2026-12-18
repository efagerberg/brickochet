use bevy::prelude::*;
use test_case::test_case;

use crate::{physics::collision_detection, test_utils};

#[derive(Clone, Default)]
struct SweepAabbAabbCase {
    a: collision_detection::AabbBodyData,
    b: collision_detection::AabbBodyData,
    dt: f32,
    expected: Option<collision_detection::SweepCollision>,
}

fn assert_sweep_collision_approx_eq(
    actual: collision_detection::SweepCollision,
    expected: collision_detection::SweepCollision,
) {
    test_utils::assertions::assert_floats_approx_eq(
        [
            actual.t,
            actual.normal.x,
            actual.normal.y,
            actual.normal.z,
            actual.center_at_impact.x,
            actual.center_at_impact.y,
            actual.center_at_impact.z,
        ],
        [
            expected.t,
            expected.normal.x,
            expected.normal.y,
            expected.normal.z,
            expected.center_at_impact.x,
            expected.center_at_impact.y,
            expected.center_at_impact.z,
        ],
    );
}

#[test_case(
    SweepAabbAabbCase {
        a: collision_detection::AabbBodyData {
            position: Vec3::new(-5.0, 0.0, 0.0),
            velocity: Vec3::new(10.0, 0.0, 0.0),
            half_extents: Vec3::splat(0.5),
        },
        b: collision_detection::AabbBodyData {
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            half_extents: Vec3::new(1.0, 1.0, 1.0),
        },
        dt: 1.0,
        expected: Some(collision_detection::SweepCollision {
            t: 0.35,
            normal: Vec3::new(-1.0, 0.0, 0.0),
            center_at_impact: Vec3::new(-1.5, 0.0, 0.0),
        }),
    }; "straight-line collision on the x face, single dominant axis"
)]
#[test_case(
    SweepAabbAabbCase {
        a: collision_detection::AabbBodyData {
            position: Vec3::new(-2.0, -2.0, 0.0),
            velocity: Vec3::new(4.0, 3.0, 0.0),
            half_extents: Vec3::ZERO,
        },
        b: collision_detection::AabbBodyData {
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            half_extents: Vec3::new(1.0, 1.0, 1.0),
        },
        dt: 1.0,
        expected: Some(collision_detection::SweepCollision {
            t: 1.0 / 3.0,
            normal: Vec3::new(0.0, -1.0, 0.0),
            center_at_impact: Vec3::new(-2.0 / 3.0, -1.0, 0.0),
        }),
    }; "diagonal collision where y-slab entry is later than x-slab entry, so y wins"
)]
#[test_case(
    SweepAabbAabbCase {
        a: collision_detection::AabbBodyData {
            position: Vec3::new(-5.0, 5.0, 0.0),
            velocity: Vec3::new(10.0, 0.0, 0.0),
            half_extents: Vec3::splat(0.5),
        },
        b: collision_detection::AabbBodyData {
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            half_extents: Vec3::new(1.0, 1.0, 1.0),
        },
        dt: 1.0,
        expected: None,
    }; "no collision - path stays entirely outside the y-slab"
)]
#[test_case(
    SweepAabbAabbCase {
        a: collision_detection::AabbBodyData {
            position: Vec3::new(5.0, 0.0, 0.0),
            velocity: Vec3::new(10.0, 0.0, 0.0),
            half_extents: Vec3::splat(0.5),
        },
        b: collision_detection::AabbBodyData {
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            half_extents: Vec3::new(1.0, 1.0, 1.0),
        },
        dt: 1.0,
        expected: None,
    }; "no collision - moving away, overlap interval is entirely before t=0"
)]
#[test_case(
    SweepAabbAabbCase {
        a: collision_detection::AabbBodyData {
            position: Vec3::ZERO,
            velocity: Vec3::new(5.0, 0.0, 0.0),
            half_extents: Vec3::splat(0.1),
        },
        b: collision_detection::AabbBodyData {
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            half_extents: Vec3::new(1.0, 1.0, 1.0),
        },
        dt: 1.0,
        expected: Some(collision_detection::SweepCollision {
            t: 0.0,
            normal: Vec3::new(-1.0, 0.0, 0.0),
            center_at_impact: Vec3::ZERO,
        }),
    }; "regression: already overlapping at frame start reports an immediate collision at t=0, not a wrong-axis collision"
)]
#[test_case(
    SweepAabbAabbCase {
        a: collision_detection::AabbBodyData {
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            half_extents: Vec3::splat(0.1),
        },
        b: collision_detection::AabbBodyData {
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            half_extents: Vec3::new(1.0, 1.0, 1.0),
        },
        dt: 1.0,
        expected: None,
    }; "stationary box already inside the other has no directed entry, so no collision is reported"
)]
#[test_case(
    SweepAabbAabbCase {
        a: collision_detection::AabbBodyData {
            position: Vec3::new(-10.0, 0.0, 0.0),
            velocity: Vec3::new(9.0, 0.0, 0.0),
            half_extents: Vec3::ZERO,
        },
        b: collision_detection::AabbBodyData {
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            half_extents: Vec3::new(1.0, 1.0, 1.0),
        },
        dt: 1.0,
        expected: Some(collision_detection::SweepCollision {
            t: 1.0,
            normal: Vec3::new(-1.0, 0.0, 0.0),
            center_at_impact: Vec3::new(-1.0, 0.0, 0.0),
        }),
    }; "boundary: entry happens at exactly t=1.0, inclusive, still counts as a collision"
)]
#[test_case(
    SweepAabbAabbCase {
        a: collision_detection::AabbBodyData {
            position: Vec3::new(-10.0, 0.0, 0.0),
            velocity: Vec3::new(8.9, 0.0, 0.0),
            half_extents: Vec3::ZERO,
        },
        b: collision_detection::AabbBodyData {
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            half_extents: Vec3::new(1.0, 1.0, 1.0),
        },
        dt: 1.0,
        expected: None,
    }; "boundary: entry happens just after t=1.0, so this frame reports no collision"
)]
#[test_case(
    SweepAabbAabbCase {
        a: collision_detection::AabbBodyData {
            position: Vec3::new(-1.0, -6.0, 0.0),
            velocity: Vec3::new(10.0, 10.0, 0.0),
            half_extents: Vec3::ZERO,
        },
        b: collision_detection::AabbBodyData {
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            half_extents: Vec3::new(1.0, 1.0, 1.0),
        },
        dt: 1.0,
        expected: None,
    }; "no collision - x-slab and y-slab windows never overlap, mid-loop early-out"
)]
#[test_case(
    SweepAabbAabbCase {
        a: collision_detection::AabbBodyData {
            position: Vec3::new(-5.0, 0.0, 0.0),
            velocity: Vec3::new(5.0, 0.0, 0.0),
            half_extents: Vec3::splat(0.5),
        },
        b: collision_detection::AabbBodyData {
            position: Vec3::new(5.0, 0.0, 0.0),
            velocity: Vec3::new(-5.0, 0.0, 0.0),
            half_extents: Vec3::new(1.0, 1.0, 1.0),
        },
        dt: 1.0,
        expected: Some(collision_detection::SweepCollision {
            t: 0.85,
            normal: Vec3::new(-1.0, 0.0, 0.0),
            center_at_impact: Vec3::new(-0.75, 0.0, 0.0),
        }),
    }; "Both boxes moving toward each other"
)]
// --- Regression cases for the position-based normal fix ---
//
// Below this point: cases specifically targeting the bug where, while
// already overlapping, deriving the normal from the direction of motion
// could report a normal that contradicts where the moving box actually is.
// This showed up in play as a ball grazing a wall along a mostly-tangential
// path: the motion's sign was dominated by float noise from one frame to the
// next, so the reported normal flip-flopped and the ball never cleanly
// separated.
// Embedded near the min-x face and actively separating: the normal must
// follow position (-x), not the sign of the motion.
#[test_case(
    SweepAabbAabbCase {
        a: collision_detection::AabbBodyData {
            position: Vec3::new(-1.05, 0.0, 0.0),
            velocity: Vec3::new(-0.01, 0.0, 0.0),
            half_extents: Vec3::splat(0.1),
        },
        b: collision_detection::AabbBodyData {
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            half_extents: Vec3::new(1.0, 1.0, 1.0),
        },
        dt: 1.0,
        expected: Some(collision_detection::SweepCollision {
            t: 0.0,
            normal: Vec3::new(-1.0, 0.0, 0.0),
            center_at_impact: Vec3::new(-1.05, 0.0, 0.0),
        }),
    }; "regression: already overlapping with separating motion reports the position-derived normal, not a sign-flipped one"
)]
// Same overlap, but pressing further in: position and motion agree.
#[test_case(
    SweepAabbAabbCase {
        a: collision_detection::AabbBodyData {
            position: Vec3::new(-1.05, 0.0, 0.0),
            velocity: Vec3::new(-3.0, 0.0, 0.0),
            half_extents: Vec3::splat(0.1),
        },
        b: collision_detection::AabbBodyData {
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            half_extents: Vec3::new(1.0, 1.0, 1.0),
        },
        dt: 1.0,
        expected: Some(collision_detection::SweepCollision {
            t: 0.0,
            normal: Vec3::new(-1.0, 0.0, 0.0),
            center_at_impact: Vec3::new(-1.05, 0.0, 0.0),
        }),
    }; "already overlapping with motion still pressing into the same face - position and motion agree"
)]
// At the exact center, position gives no side, so fall back to motion.
#[test_case(
    SweepAabbAabbCase {
        a: collision_detection::AabbBodyData {
            position: Vec3::ZERO,
            velocity: Vec3::new(-3.0, 0.0, 0.0),
            half_extents: Vec3::splat(0.1),
        },
        b: collision_detection::AabbBodyData {
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            half_extents: Vec3::new(1.0, 1.0, 1.0),
        },
        dt: 1.0,
        expected: Some(collision_detection::SweepCollision {
            t: 0.0,
            normal: Vec3::new(1.0, 0.0, 0.0),
            center_at_impact: Vec3::ZERO,
        }),
    }; "regression: position gives no side signal at the box's exact center, falls back to motion-based normal"
)]
fn test_sweep_aabb_aabb(case: SweepAabbAabbCase) {
    let actual = collision_detection::sweep_aabb_aabb(case.a, case.b, case.dt);

    match (actual, case.expected) {
        (Some(actual), Some(expected)) => assert_sweep_collision_approx_eq(actual, expected),
        (None, None) => {}
        (actual, expected) => panic!("expected {expected:?}, got {actual:?} (Some/None mismatch)"),
    }
}

#[derive(Clone, Default)]
struct SweepAabbPlaneCase {
    a: collision_detection::AabbBodyData,
    b: collision_detection::PlaneBodyData,
    dt: f32,
    expected: Option<collision_detection::SweepCollision>,
}

// The ball is a cube (half-size 0.5). The paddle faces +z and is one-sided:
// only a ball in front of it (positive z) and moving toward it can hit.
#[test_case(
    SweepAabbPlaneCase {
        a: collision_detection::AabbBodyData {
            position: Vec3::new(0.0, 0.0, 5.0),
            velocity: Vec3::new(0.0, 0.0, -10.0),
            half_extents: Vec3::splat(0.5),
        },
        b: collision_detection::PlaneBodyData {
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            normal: Vec3::new(0.0, 0.0, 1.0),
            half_extents: Vec2::new(2.0, 1.0),
        },
        dt: 1.0,
        expected: Some(collision_detection::SweepCollision {
            t: 0.45,
            normal: Vec3::new(0.0, 0.0, 1.0),
            center_at_impact: Vec3::new(0.0, 0.0, 0.5),
        }),
    }; "straight-on collision on the plane's face, approaching from the front"
)]
#[test_case(
    SweepAabbPlaneCase {
        a: collision_detection::AabbBodyData {
            position: Vec3::new(1.5, 0.5, 5.0),
            velocity: Vec3::new(0.0, 0.0, -10.0),
            half_extents: Vec3::splat(0.5),
        },
        b: collision_detection::PlaneBodyData {
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            normal: Vec3::new(0.0, 0.0, 1.0),
            half_extents: Vec2::new(2.0, 1.0),
        },
        dt: 1.0,
        expected: Some(collision_detection::SweepCollision {
            t: 0.45,
            normal: Vec3::new(0.0, 0.0, 1.0),
            center_at_impact: Vec3::new(1.5, 0.5, 0.5),
        }),
    }; "collision offset from center but comfortably within the paddle's bounds"
)]
#[test_case(
    SweepAabbPlaneCase {
        a: collision_detection::AabbBodyData {
            position: Vec3::new(3.5, 0.0, 5.0),
            velocity: Vec3::new(0.0, 0.0, -10.0),
            half_extents: Vec3::splat(0.5),
        },
        b: collision_detection::PlaneBodyData {
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            normal: Vec3::new(0.0, 0.0, 1.0),
            half_extents: Vec2::new(2.0, 1.0),
        },
        dt: 1.0,
        expected: None,
    }; "no collision - tangential position is well past the paddle's edge, even with the ball's size added"
)]
#[test_case(
    SweepAabbPlaneCase {
        a: collision_detection::AabbBodyData {
            position: Vec3::new(0.0, 0.0, 5.0),
            velocity: Vec3::new(0.0, 0.0, -3.0),
            half_extents: Vec3::splat(0.5),
        },
        b: collision_detection::PlaneBodyData {
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            normal: Vec3::new(0.0, 0.0, 1.0),
            half_extents: Vec2::new(2.0, 1.0),
        },
        dt: 1.0,
        expected: None,
    }; "no collision - normal-axis approach doesn't reach the plane within this frame"
)]
// Ball overlaps the plane and is moving into it.
#[test_case(
    SweepAabbPlaneCase {
        a: collision_detection::AabbBodyData {
            position: Vec3::ZERO,
            velocity: Vec3::new(0.0, 0.0, -5.0),
            half_extents: Vec3::splat(0.5),
        },
        b: collision_detection::PlaneBodyData {
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            normal: Vec3::new(0.0, 0.0, 1.0),
            half_extents: Vec2::new(2.0, 1.0),
        },
        dt: 1.0,
        expected: Some(collision_detection::SweepCollision {
            t: 0.0,
            normal: Vec3::new(0.0, 0.0, 1.0),
            center_at_impact: Vec3::ZERO,
        }),
    }; "regression: already overlapping the plane at frame start reports an immediate collision at t=0"
)]
#[test_case(
    SweepAabbPlaneCase {
        a: collision_detection::AabbBodyData {
            position: Vec3::new(0.0, 0.0, 5.5),
            velocity: Vec3::new(0.0, 0.0, -5.0),
            half_extents: Vec3::splat(0.5),
        },
        b: collision_detection::PlaneBodyData {
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            normal: Vec3::new(0.0, 0.0, 1.0),
            half_extents: Vec2::new(2.0, 1.0),
        },
        dt: 1.0,
        expected: Some(collision_detection::SweepCollision {
            t: 1.0,
            normal: Vec3::new(0.0, 0.0, 1.0),
            center_at_impact: Vec3::new(0.0, 0.0, 0.5),
        }),
    }; "boundary: entry happens at exactly t=1.0, inclusive, still counts as a collision"
)]
#[test_case(
    SweepAabbPlaneCase {
        a: collision_detection::AabbBodyData {
            position: Vec3::new(0.0, 0.0, 5.6),
            velocity: Vec3::new(0.0, 0.0, -5.0),
            half_extents: Vec3::splat(0.5),
        },
        b: collision_detection::PlaneBodyData {
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            normal: Vec3::new(0.0, 0.0, 1.0),
            half_extents: Vec2::new(2.0, 1.0),
        },
        dt: 1.0,
        expected: None,
    }; "boundary: entry happens just after t=1.0, so this frame reports no collision"
)]
#[test_case(
    SweepAabbPlaneCase {
        a: collision_detection::AabbBodyData {
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            half_extents: Vec3::splat(0.5),
        },
        b: collision_detection::PlaneBodyData {
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            normal: Vec3::new(0.0, 0.0, 1.0),
            half_extents: Vec2::new(2.0, 1.0),
        },
        dt: 1.0,
        expected: None,
    }; "stationary ball already touching the plane has no directed entry, so no collision is reported"
)]
// The plane does all the moving; the ball's center stays where it was.
#[test_case(
    SweepAabbPlaneCase {
        a: collision_detection::AabbBodyData {
            position: Vec3::new(0.0, 0.0, 5.0),
            velocity: Vec3::ZERO,
            half_extents: Vec3::splat(0.5),
        },
        b: collision_detection::PlaneBodyData {
            position: Vec3::new(0.0, 0.0, -5.0),
            velocity: Vec3::new(0.0, 0.0, 10.0),
            normal: Vec3::new(0.0, 0.0, 1.0),
            half_extents: Vec2::new(2.0, 1.0),
        },
        dt: 1.0,
        expected: Some(collision_detection::SweepCollision {
            t: 0.95,
            normal: Vec3::new(0.0, 0.0, 1.0),
            center_at_impact: Vec3::new(0.0, 0.0, 5.0),
        }),
    }; "moving plane meets a stationary ball - contact point still correct in world space"
)]
#[test_case(
    SweepAabbPlaneCase {
        a: collision_detection::AabbBodyData {
            position: Vec3::new(2.6, 0.0, 5.0),
            velocity: Vec3::new(0.0, 0.0, -10.0),
            half_extents: Vec3::splat(0.5),
        },
        b: collision_detection::PlaneBodyData {
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            normal: Vec3::new(0.0, 0.0, 1.0),
            half_extents: Vec2::new(2.0, 1.0),
        },
        dt: 1.0,
        expected: None,
    }; "no collision - even with the ball's size added (2.5), its center at 2.6 is still past the edge"
)]
#[test_case(
    SweepAabbPlaneCase {
        a: collision_detection::AabbBodyData {
            position: Vec3::new(5.0, 0.0, 0.0),
            velocity: Vec3::new(-10.0, 0.0, 0.0),
            half_extents: Vec3::splat(0.5),
        },
        b: collision_detection::PlaneBodyData {
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            normal: Vec3::new(1.0, 0.0, 0.0),
            half_extents: Vec2::new(1.5, 3.0),
        },
        dt: 1.0,
        expected: Some(collision_detection::SweepCollision {
            t: 0.45,
            normal: Vec3::new(1.0, 0.0, 0.0),
            center_at_impact: Vec3::new(0.5, 0.0, 0.0),
        }),
    }; "plane facing +x instead of +z - tangent axes correctly resolve to y and z"
)]
// --- One-sided behavior and the rim ---
#[test_case(
    SweepAabbPlaneCase {
        a: collision_detection::AabbBodyData {
            position: Vec3::new(0.0, 0.0, -5.0),
            velocity: Vec3::new(0.0, 0.0, 10.0),
            half_extents: Vec3::splat(0.5),
        },
        b: collision_detection::PlaneBodyData {
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            normal: Vec3::new(0.0, 0.0, 1.0),
            half_extents: Vec2::new(2.0, 1.0),
        },
        dt: 1.0,
        expected: None,
    }; "no collision - ball is fully behind the plane, so a missed paddle lets it pass"
)]
#[test_case(
    SweepAabbPlaneCase {
        a: collision_detection::AabbBodyData {
            position: Vec3::new(0.0, 0.0, 2.0),
            velocity: Vec3::new(0.0, 0.0, 5.0),
            half_extents: Vec3::splat(0.5),
        },
        b: collision_detection::PlaneBodyData {
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            normal: Vec3::new(0.0, 0.0, 1.0),
            half_extents: Vec2::new(2.0, 1.0),
        },
        dt: 1.0,
        expected: None,
    }; "no collision - ball in front is moving away from the plane"
)]
// The ball's center is slightly behind the plane but it still touches the
// face (within its half-size), so it bounces back to the front.
#[test_case(
    SweepAabbPlaneCase {
        a: collision_detection::AabbBodyData {
            position: Vec3::new(0.0, 0.0, -0.3),
            velocity: Vec3::new(0.0, 0.0, -1.0),
            half_extents: Vec3::splat(0.5),
        },
        b: collision_detection::PlaneBodyData {
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            normal: Vec3::new(0.0, 0.0, 1.0),
            half_extents: Vec2::new(2.0, 1.0),
        },
        dt: 1.0,
        expected: Some(collision_detection::SweepCollision {
            t: 0.0,
            normal: Vec3::new(0.0, 0.0, 1.0),
            center_at_impact: Vec3::new(0.0, 0.0, -0.3),
        }),
    }; "ball slightly behind the plane but still touching is pushed back to the front"
)]
// Overlapping near the edge: the nearest face is a side face, but the hit
// still reports the front-face normal instead of letting the ball through.
#[test_case(
    SweepAabbPlaneCase {
        a: collision_detection::AabbBodyData {
            position: Vec3::new(2.4, 0.0, 0.3),
            velocity: Vec3::new(0.0, 0.0, -1.0),
            half_extents: Vec3::splat(0.5),
        },
        b: collision_detection::PlaneBodyData {
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            normal: Vec3::new(0.0, 0.0, 1.0),
            half_extents: Vec2::new(2.0, 1.0),
        },
        dt: 1.0,
        expected: Some(collision_detection::SweepCollision {
            t: 0.0,
            normal: Vec3::new(0.0, 0.0, 1.0),
            center_at_impact: Vec3::new(2.4, 0.0, 0.3),
        }),
    }; "overlapping near the paddle's edge still reports a front-face hit at t=0"
)]
// By design the rim is not rejected: a ball arriving mostly sideways still
// counts as a front-face hit, so the ball is sent back and never slips past.
#[test_case(
    SweepAabbPlaneCase {
        a: collision_detection::AabbBodyData {
            position: Vec3::new(3.2, 0.0, 0.4),
            velocity: Vec3::new(-2.0, 0.0, -0.1),
            half_extents: Vec3::splat(0.5),
        },
        b: collision_detection::PlaneBodyData {
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            normal: Vec3::new(0.0, 0.0, 1.0),
            half_extents: Vec2::new(2.0, 1.0),
        },
        dt: 1.0,
        expected: Some(collision_detection::SweepCollision {
            t: 0.35,
            normal: Vec3::new(0.0, 0.0, 1.0),
            center_at_impact: Vec3::new(2.5, 0.0, 0.365),
        }),
    }; "ball sliding in from the side across the rim reports a front-face hit"
)]
fn test_sweep_aabb_plane(case: SweepAabbPlaneCase) {
    let actual = collision_detection::sweep_aabb_plane(case.a, case.b, case.dt);

    match (actual, case.expected) {
        (Some(actual), Some(expected)) => assert_sweep_collision_approx_eq(actual, expected),
        (None, None) => {}
        (actual, expected) => panic!("expected {expected:?}, got {actual:?} (Some/None mismatch)"),
    }
}
