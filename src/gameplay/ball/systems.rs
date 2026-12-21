use bevy::prelude::*;

use crate::{
    audio,
    gameplay::{ball, paddle, player, playfield},
    physics, rendering, states,
};

pub fn ball_to_paddle_distance_glow(
    ball_query: Query<(Entity, &Transform), With<physics::components::SphereCollider>>,
    paddle_query: Single<
        &Transform,
        (
            With<paddle::components::Paddle>,
            With<player::components::Player>,
        ),
    >,
    goal_query: Query<(&playfield::components::Goal, &Transform)>,
    playfield: Res<playfield::resources::Playfield>,
    mut messages: MessageWriter<rendering::messages::MaterialColorsChangedMessage>,
) {
    let paddle_transform = paddle_query.into_inner();
    for (ball_entity, ball_transform) in ball_query {
        let enemy_goal = goal_query
            .iter()
            .find(|(goal, _)| **goal == playfield::components::Goal::Enemy);

        if let Some((_, goal_transform)) = enemy_goal {
            let ball_z = ball_transform.translation.z;
            let distance = (paddle_transform.translation.z - ball_z).abs();
            let max_distance =
                (paddle_transform.translation.z - goal_transform.translation.z).abs();
            let t = (distance / max_distance).clamp(0.0, 1.0); // 0 if far, 1 if very closet);
            let new_color = LinearRgba::mix(
                &playfield.ball_distance_near_color,
                &playfield.ball_distance_far_color,
                t,
            );
            messages.write(rendering::messages::MaterialColorsChangedMessage {
                entity: ball_entity,
                emissive: Some(new_color),
                base_color: None,
            });
        }
    }
}

pub fn spawn_ball(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    asset_server: Res<AssetServer>,
) {
    let ball_modifiers = ball::components::BallModifiers::starting();
    let ball_texture_handle = asset_server.get_handle("textures/ball.png").unwrap();
    let ball_material = materials.add(StandardMaterial {
        base_color_texture: Some(ball_texture_handle),
        base_color: Color::srgba(1.0, 1.0, 1.0, 0.95), // tint, WHITE means no tint so texture colors show as-is
        emissive: LinearRgba::rgb(0.01, 0.02, 0.01),
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    commands.spawn((
        ball_modifiers,
        Name::new("Ball"),
        physics::components::Curve::default(),
        physics::components::Velocity(ball_modifiers.base_velocity),
        physics::components::SphereCollider {
            radius: ball_modifiers.base_radius,
        },
        physics::components::DynamicBody,
        Transform::default(),
        GlobalTransform::default(),
        Mesh3d(meshes.add(Sphere::new(ball_modifiers.base_radius))),
        MeshMaterial3d(ball_material),
        DespawnOnExit(states::GameState::Gameplay),
        audio::components::CollisionSFX {
            handle: asset_server
                .get_handle::<AudioSource>("audio/tennisBallHit.ogg")
                .unwrap(),
            volume: 1.0,
        },
    ));
}
