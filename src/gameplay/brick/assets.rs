use bevy::prelude::*;
use serde;

use crate::gameplay::brick::key_frames;

#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub enum LightFXType {
    Pulse {
        speed: f32,
        color: [f32; 3],
    },
    Wave {
        speed: f32,
        color: [f32; 3],
    },
    Strobe {
        speed: f32,
        color: [f32; 3],
    },
    Interference {
        freq1: f32,
        freq2: f32,
        color: [f32; 3],
    },
}

#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct LightFX {
    pub effect_type: LightFXType,
    pub intensity: f32,
}

#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct CollisionSFX {
    pub path: String,
    pub volume: f32,
}

#[derive(serde::Deserialize, bevy::asset::Asset, bevy::reflect::TypePath, Clone)]
pub struct BrickAsset {
    pub name: String,
    pub health: u8,
    pub collision_sfx: Option<CollisionSFX>,
    pub light_fx: Option<LightFX>,
    pub ricochet_effect: Option<RicochetEffectDef>,
}

#[derive(Copy, Clone, serde::Deserialize)]
pub enum EffectDriver {
    Time { duration_seconds: f32 },
    DistanceToPlayer,
}

#[derive(Clone, serde::Deserialize)]
pub struct RicochetEffectDef {
    pub driver: EffectDriver,
    pub attribute: RicochetEffectAttribute,
}

#[derive(Clone, serde::Deserialize)]
pub enum RicochetEffectAttribute {
    Speed(ScalarCurve),
    Curve(Vec2Curve),
    Size(ScalarCurve),
}

#[derive(Clone, serde::Deserialize)]
pub struct ScalarCurve {
    pub key_frames: Vec<key_frames::KeyFrame<f32>>,
}

#[derive(Clone, serde::Deserialize)]
pub struct Vec2Curve {
    pub key_frames: Vec<key_frames::KeyFrame<Vec2>>,
}

#[derive(serde::Deserialize, Debug, Clone)]
pub enum BrickLayout {
    Manual(BrickPlacement),
    Sequence(BrickSequence),
}
impl BrickLayout {
    pub fn placements(&self) -> impl Iterator<Item = BrickPlacement> + '_ {
        // (bricks pattern, first center, size, count, bricks per row, column step, row step)
        let (bricks, first, size, count, columns, step_x, step_y) = match &self {
            BrickLayout::Manual(p) => (
                std::slice::from_ref(&p.brick),
                p.position,
                p.size,
                1,
                1,
                Vec3::ZERO,
                Vec3::ZERO,
            ),
            BrickLayout::Sequence(sequence) => {
                let size = sequence.size;
                let (count, columns, step_x, step_y) = match &sequence.arrangement {
                    BrickArrangement::Axis {
                        direction,
                        count,
                        gap,
                    } => {
                        let c = *count as usize;
                        (c, c, *direction * (size + Vec3::splat(*gap)), Vec3::ZERO)
                    }
                    BrickArrangement::Grid { width, height, gap } => (
                        *width as usize * *height as usize,
                        *width as usize,
                        Vec3::new(size.x + gap.x, 0.0, 0.0),
                        Vec3::new(0.0, size.y + gap.y, 0.0),
                    ),
                };
                (
                    sequence.bricks.as_slice(),
                    sequence.origin,
                    size,
                    count,
                    columns,
                    step_x,
                    step_y,
                )
            }
        };

        let n_bricks = bricks.len();
        let count = if n_bricks == 0 || columns == 0 {
            warn!("brick layout does not generate any bricks");
            0
        } else {
            count
        };

        (0..count).map(move |i| BrickPlacement {
            brick: bricks[i % n_bricks].clone(),
            position: first + step_x * (i % columns) as f32 + step_y * (i / columns) as f32,
            size,
        })
    }
}

#[derive(serde::Deserialize, Debug, Clone)]
pub struct BrickSequence {
    pub bricks: Vec<String>,
    pub origin: Vec3,
    pub arrangement: BrickArrangement,
    pub size: Vec3,
}

#[derive(serde::Deserialize, Debug, Clone)]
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

#[derive(serde::Deserialize, Clone, Debug, PartialEq, Default)]
pub struct BrickPlacement {
    pub brick: String,
    pub position: Vec3,
    pub size: Vec3,
}
