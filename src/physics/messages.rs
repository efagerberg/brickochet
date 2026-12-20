use bevy::prelude::*;

use crate::physics::collision_detection;

#[derive(Message, Debug, PartialEq, Copy, Clone)]
pub struct CollisionMessage {
    pub a: Entity,
    pub b: Entity,
    pub collision: collision_detection::SweepCollision,
}
