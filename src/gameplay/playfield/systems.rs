use bevy::prelude::*;

use crate::{
    gameplay::{ball, brick, playfield},
    physics,
};

pub fn track_ball_with_depth_line(
    ball_query: Query<
        &Transform,
        (
            With<physics::components::SphereCollider>,
            Without<playfield::components::DepthLine>,
        ),
    >,
    mut lines: Query<&mut Transform, With<playfield::components::DepthLine>>,
) {
    for ball_transform in ball_query {
        let tracking_z = ball_transform.translation.z;
        for mut line_transform in &mut lines {
            line_transform.translation.z = tracking_z;
        }
    }
}

pub fn handle_wall_collision(
    mut commands: Commands,
    mut messages: MessageReader<physics::messages::CollisionMessage>,
    mut sphere_query: Query<
        (
            &ball::components::BallModifiers,
            &mut Transform,
            &mut physics::components::Velocity,
            &mut physics::components::Curve,
        ),
        With<physics::components::SphereCollider>,
    >,
    player_goal_query: Query<
        Entity,
        (
            With<playfield::components::PlayerGoal>,
            With<physics::components::CuboidCollider>,
        ),
    >,
    enemy_goal_query: Query<
        Entity,
        (
            With<playfield::components::EnemyGoal>,
            With<physics::components::CuboidCollider>,
        ),
    >,
) {
    for message in messages.read() {
        let Ok((ball_modifiers, mut ball_transform, mut ball_velocity, mut curve)) =
            sphere_query.get_mut(message.a)
        else {
            continue;
        };

        if player_goal_query.contains(message.b) {
            commands.entity(message.a).remove::<(
                brick::components::RicochetCurveEffect,
                brick::components::RicochetSizeEffect,
                brick::components::RicochetSpeedEffect,
            )>();
            ball_transform.translation = Vec3::ZERO;
            ball_transform.scale = Vec3::ONE;
            ball_transform.rotation = Quat::IDENTITY;
            ball_velocity.0 = ball_modifiers.base_velocity;
            curve.0 = Vec2::ZERO;
        } else if enemy_goal_query.contains(message.b) {
            // For now clear curve on ball wall. In Curveball the ball spin is set when
            // the enemy AI hits the ball, this tries to mimic that feel. Probably when
            // bricks are added, they will do the same.
            curve.0 = Vec2::ZERO;
        }
    }
}
