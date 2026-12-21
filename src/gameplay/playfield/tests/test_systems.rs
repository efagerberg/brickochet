use bevy::prelude::*;
use test_case::test_case;

use crate::{
    gameplay::{ball, playfield},
    physics, rendering, utils,
};

#[derive(Debug)]
struct TrackBallWithDepthLineCase {
    ball_z: f32,
}

#[test_case(
    TrackBallWithDepthLineCase {
        ball_z: 0.001,
    };
    "Follows ball moving in"
)]
#[test_case(
    TrackBallWithDepthLineCase {
        ball_z: -0.001,
    };
    "Follows ball moving out"
)]
fn test_track_ball_with_depth_line_tracks_ball_as_expected(case: TrackBallWithDepthLineCase) {
    let mut app = App::new();
    let (ball_entity, line_entity) = run_tracking(&mut app, case.ball_z);

    let ball_transform = app.world().get::<Transform>(ball_entity).unwrap();
    let line_transform = app.world().get::<Transform>(line_entity).unwrap();

    assert_eq!(ball_transform.translation.z, line_transform.translation.z);
}

fn run_tracking(app: &mut App, ball_z: f32) -> (Entity, Entity) {
    let ball_modifiers = ball::components::BallModifiers::starting();
    let ball_entity = app
        .world_mut()
        .spawn((
            ball_modifiers,
            Transform::from_translation(Vec3::Z * ball_z),
            physics::components::SphereCollider {
                radius: ball_modifiers.base_radius,
            },
        ))
        .id();

    let line_entity = app
        .world_mut()
        .spawn((
            playfield::components::DepthLine,
            Transform::from_translation(Vec3::Z),
        ))
        .id();

    app.add_message::<rendering::messages::MaterialColorsChangedMessage>();
    app.add_systems(Update, playfield::systems::track_ball_with_depth_line);

    app.update();

    (ball_entity, line_entity)
}

enum CollidingWallType {
    Player,
    Enemy,
}

struct WallCollisionHandlerCase {
    position: Vec3,
    velocity: Vec3,
    curve: Vec2,
    colliding_wall_type: Option<CollidingWallType>,
    expected_position: Vec3,
    expected_velocity: Vec3,
    expected_curve: Vec2,
}

#[test_case(
    WallCollisionHandlerCase {
        position: Vec3::new(0.0, 0.0, -1.0),
        velocity: -Vec3::Z,
        curve: Vec2::Y,
        colliding_wall_type: Some(CollidingWallType::Enemy),
        expected_position: Vec3::new(0.0, 0.0, -1.0),
        expected_velocity: -Vec3::Z,
        expected_curve: Vec2::ZERO,
    };
    "enemy goal clears curve only"
)]
#[test_case(
    WallCollisionHandlerCase {
        position: Vec3::new(0.0, 0.0, 1.0),
        velocity: Vec3::Z,
        curve: -Vec2::Y,
        colliding_wall_type: Some(CollidingWallType::Player),
        expected_position: Vec3::ZERO,
        expected_velocity: Vec3::Z,
        expected_curve: Vec2::ZERO,
    };
    "player goal resets position and clears curve"
)]
#[test_case(
    WallCollisionHandlerCase {
        position: Vec3::ZERO,
        velocity: Vec3::new(0.5, -0.5, 1.0),
        curve: Vec2::X,
        colliding_wall_type: None,
        expected_position: Vec3::ZERO,
        expected_velocity: Vec3::new(0.5, -0.5, 1.0),
        expected_curve: Vec2::X,
    };
    "no collision leaves ball unchanged"
)]
fn handle_wall_collision_system(case: WallCollisionHandlerCase) {
    let mut app = App::new();

    let ball_entity = setup_wall_collision_case(&mut app, &case);

    app.add_systems(Update, playfield::systems::handle_wall_collision);
    app.update();

    utils::tests::assertions::assert_vec3_approx_eq(
        app.world()
            .get::<Transform>(ball_entity)
            .unwrap()
            .translation,
        case.expected_position,
    );

    utils::tests::assertions::assert_vec3_approx_eq(
        app.world()
            .get::<physics::components::Velocity>(ball_entity)
            .unwrap()
            .0,
        case.expected_velocity,
    );

    utils::tests::assertions::assert_vec2_approx_eq(
        app.world()
            .get::<physics::components::Curve>(ball_entity)
            .unwrap()
            .0,
        case.expected_curve,
    );
}

fn setup_wall_collision_case(app: &mut App, case: &WallCollisionHandlerCase) -> Entity {
    let mut modifiers = ball::components::BallModifiers::starting();
    modifiers.base_velocity = case.velocity;

    let ball_entity = app
        .world_mut()
        .spawn((
            modifiers,
            Transform::from_translation(case.position),
            physics::components::SphereCollider {
                radius: modifiers.base_radius,
            },
            physics::components::Velocity(case.velocity),
            physics::components::Curve(case.curve),
        ))
        .id();

    app.add_message::<physics::messages::CollisionMessage>();

    let wall_entity = app
        .world_mut()
        .spawn(physics::components::CuboidCollider {
            half_extents: Vec3::ONE,
        })
        .id();

    match case.colliding_wall_type {
        Some(CollidingWallType::Player) => {
            app.world_mut()
                .entity_mut(wall_entity)
                .insert(playfield::components::PlayerGoal);
        }
        Some(CollidingWallType::Enemy) => {
            app.world_mut()
                .entity_mut(wall_entity)
                .insert(playfield::components::EnemyGoal);
        }
        None => (),
    }

    app.world_mut()
        .resource_mut::<Messages<physics::messages::CollisionMessage>>()
        .write(physics::messages::CollisionMessage {
            a: ball_entity,
            b: wall_entity,
            collision: physics::collision_detection::SweepCollision {
                center_at_impact: case.position,
                normal: Vec3::Z,
                t: 0.1,
            },
        });

    ball_entity
}
