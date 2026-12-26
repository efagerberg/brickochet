use bevy::prelude::*;

use crate::{
    gameplay::{ball, brick, playfield},
    physics, states, utils,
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

pub fn spawn_playfield(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let half_size = Vec3::new(10.0, 5.0, 20.0);
    let wall_material = materials.add(Color::srgb(0.0, 0.0, 0.0));
    let clear_wall_material = materials.add(Color::srgba(0.0, 0.0, 0.0, 0.0));

    let line_thickness = 0.25;

    let mut children = vec![];

    let line_highlight_color = LinearRgba::rgb(0.0, 0.4, 0.2);

    let line_material = materials.add(StandardMaterial {
        emissive: line_highlight_color,
        ..default()
    });
    let mesh = utils::mesh_generation::generate(utils::mesh_generation::outline_geometry(
        half_size.truncate(),
        line_thickness,
    ));
    let mesh = meshes.add(mesh);

    children.push(
        commands
            .spawn((
                playfield::components::DepthLine,
                Name::new("Depth Line"),
                Mesh3d(mesh),
                MeshMaterial3d(line_material.clone()),
                Transform::from_xyz(0.0, 0.0, half_size.z),
            ))
            .id(),
    );

    spawn_playfield_walls(
        &mut commands,
        &mut meshes,
        (wall_material.clone(), clear_wall_material.clone()),
        &mut children,
        half_size,
        0.1,
    );

    let parent_entity = commands
        .spawn((
            Name::new("Playfield"),
            Transform::default(),
            GlobalTransform::default(),
            DespawnOnExit(states::GameState::Gameplay),
        ))
        .id();
    for &child in &children {
        commands.entity(parent_entity).add_child(child);
    }

    commands.insert_resource(playfield::resources::Playfield {
        ball_distance_near_color: LinearRgba::new(0.25, 0.0, 0.0, 1.0),
        ball_distance_far_color: LinearRgba::new(0.0, 0.125, 0.125, 1.0),
        half_size,
    });
}

fn spawn_playfield_walls(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    wall_materials: (Handle<StandardMaterial>, Handle<StandardMaterial>),
    children: &mut Vec<Entity>,
    playfield_half_size: Vec3,
    wall_thickness: f32,
) {
    let (solid_wall_material, clear_wall_material) = wall_materials;
    // axis 0 = X, 1 = Y, 2 = Z
    for (axis, size) in [
        // X walls (left/right)
        (
            0,
            Vec3::new(
                wall_thickness,
                2.0 * playfield_half_size.y,
                2.0 * playfield_half_size.z,
            ),
        ),
        // Y walls (floor/ceiling)
        (
            1,
            Vec3::new(
                2.0 * playfield_half_size.x,
                wall_thickness,
                2.0 * playfield_half_size.z,
            ),
        ),
        // Z walls (back/front)
        (
            2,
            Vec3::new(
                2.0 * playfield_half_size.x,
                2.0 * playfield_half_size.y,
                wall_thickness,
            ),
        ),
    ] {
        // For each side: -1 or +1
        for &side in &[-1.0, 1.0] {
            let translation = match axis {
                0 => Vec3::new(side * playfield_half_size.x, 0.0, 0.0),
                1 => Vec3::new(0.0, side * playfield_half_size.y, 0.0),
                2 => Vec3::new(0.0, 0.0, side * playfield_half_size.z),
                _ => Vec3::ZERO,
            };

            let name = match (axis, side) {
                (0, -1.0) => "Left",
                (0, 1.0) => "Right",
                (1, -1.0) => "Floor",
                (1, 1.0) => "Ceiling",
                (2, -1.0) => "Near",
                (2, 1.0) => "Far",
                _ => "Wall",
            };

            let material = if (axis, side) == (2, 1.0) {
                &clear_wall_material
            } else {
                &solid_wall_material
            };

            let wall_entity = commands
                .spawn((
                    Name::new(name),
                    Mesh3d(meshes.add(Cuboid::new(size.x, size.y, size.z))),
                    MeshMaterial3d(material.clone()),
                    Transform::from_translation(translation),
                    physics::components::CuboidCollider {
                        half_extents: size * 0.5,
                    },
                    physics::components::StaticBody,
                ))
                .id();

            if (axis, side) == (2, -1.0) {
                commands
                    .entity(wall_entity)
                    .insert(playfield::components::EnemyGoal);
            }
            if (axis, side) == (2, 1.0) {
                commands
                    .entity(wall_entity)
                    .insert(playfield::components::PlayerGoal);
            }
            children.push(wall_entity);
        }
    }
}
