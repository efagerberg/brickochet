use bevy::prelude::*;
use serde;

#[derive(serde::Deserialize, bevy::asset::Asset, bevy::reflect::TypePath)]
pub struct LevelDef {
    pub brick_layouts: Vec<BrickLayout>,
}

#[derive(serde::Deserialize, Debug)]
pub enum BrickLayout {
    Manual(BrickPlacement),
    Sequence(BrickSequence),
}

#[derive(serde::Deserialize, Debug)]
pub enum BrickSpawnOrder {
    /// Order of bricks specified, looping if the number of bricks > the number of
    /// bricks specified
    InOrder,
    Random,
}

#[derive(serde::Deserialize, Debug)]
pub enum BrickArrangement {
    Axis {
        /// (1,0,0) row, (0,1,0) column, (1,1,0) diagonal, (-1,1,0) other diagonal
        direction: Vec3,
        count: u8,
        gap: f32,
    },
    Grid {
        width: u8,
        height: u8,
        gap: Vec2,
    },
}

#[derive(serde::Deserialize, Debug)]
pub struct BrickSequence {
    pub bricks: Vec<String>,
    pub spawn_order: BrickSpawnOrder,
    pub origin: Vec3,
    pub arrangement: BrickArrangement,
    pub size: Vec3,
    pub count: u8,
    pub gap: f32,
}

/// One hand-placed brick.
#[derive(serde::Deserialize, Debug)]
pub struct BrickPlacement {
    pub brick: String,
    pub position: Vec3,
    pub size: Vec3,
}
