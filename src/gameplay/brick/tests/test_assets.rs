use bevy::prelude::*;
use test_case::test_case;

use crate::brick::assets;

struct PlacementTestCase {
    layout: assets::BrickLayout,
    expected: Vec<assets::BrickPlacement>,
}

#[test_case(
    PlacementTestCase {
        layout: assets::BrickLayout::Sequence(assets::BrickSequence{
            arrangement: assets::BrickArrangement::Axis {
                direction: Vec3::new(1.0, 0.0, 0.0),
                count: 10,
                gap: 1.0,
            },
            bricks: vec![],
            origin: Vec3::ZERO,
            size: Vec3::splat(1.0)
        }),
        expected: vec![],
    };
    "empty layout returns no placements"
)]
#[test_case(
    PlacementTestCase {
        layout: assets::BrickLayout::Manual(assets::BrickPlacement {
            brick: "fake.brick.ron".to_string(),
            position: Vec3::ZERO,
            size: Vec3::splat(1.0)
        }),
        expected: vec![assets::BrickPlacement {
            brick: "fake.brick.ron".to_string(),
            position: Vec3::ZERO,
            size: Vec3::splat(1.0)
        }],
    };
    "manual placement returns same placement"
)]
#[test_case(
    PlacementTestCase {
        layout: assets::BrickLayout::Sequence(
            assets::BrickSequence {
                bricks: vec!["1.brick.ron".to_string(), "2.brick.ron".to_string()],
                origin: Vec3::ZERO,
                arrangement: assets::BrickArrangement::Axis {
                    direction: Vec3::new(1.0, 0.0, 0.0), count: 2, gap: 0.1
                },
                size: Vec3::splat(1.0)
            }
        ),
        expected: vec![
            assets::BrickPlacement {
                brick: "1.brick.ron".to_string(),
                position: Vec3::ZERO,
                size: Vec3::splat(1.0)
            },
            assets::BrickPlacement {
                brick: "2.brick.ron".to_string(),
                position:  Vec3::new(1.1, 0.0, 0.0),
                size: Vec3::splat(1.0)
            }],
        };
    "axis sequence returns multiple placements along provided axis"
)]
#[test_case(
    PlacementTestCase {
        layout: assets::BrickLayout::Sequence(
            assets::BrickSequence {
                bricks: vec!["1.brick.ron".to_string(), "2.brick.ron".to_string()],
                origin: Vec3::ZERO,
                arrangement: assets::BrickArrangement::Axis {
                    direction: Vec3::new(1.0, 0.0, 0.0), count: 4, gap: 0.0
                },
                size: Vec3::ZERO
            }
        ),
        expected: vec![
            assets::BrickPlacement {
                brick: "1.brick.ron".to_string(),
                ..default()
            },
            assets::BrickPlacement {
                brick: "2.brick.ron".to_string(),
                ..default()
            },
            assets::BrickPlacement {
                brick: "1.brick.ron".to_string(),
                ..default()
            },
            assets::BrickPlacement {
                brick: "2.brick.ron".to_string(),
                ..default()
            }],
        };
    "axis sequence repeats bricks when count > number of bricks"
)]
#[test_case(
    PlacementTestCase {
        layout: assets::BrickLayout::Sequence(
            assets::BrickSequence {
                bricks: vec![],
                origin: Vec3::ZERO,
                arrangement: assets::BrickArrangement::Axis {
                    direction: Vec3::splat(1.0), count: 10, gap: 0.1 },
                size: Vec3::ZERO
            }
        ),
        expected: vec![]
    };
    "axis sequence returns empty when no bricks given"
)]
#[test_case(
    PlacementTestCase {
        layout: assets::BrickLayout::Sequence(
            assets::BrickSequence {
                bricks: vec!["1.brick.ron".to_string()],
                origin: Vec3::ZERO,
                arrangement: assets::BrickArrangement::Axis {
                    direction: Vec3::splat(1.0), count: 0, gap: 0.1 },
                size: Vec3::ZERO
            }
        ),
        expected: vec![]
    };
    "axis sequence returns empty when 0 count"
)]
#[test_case(
    PlacementTestCase {
        layout: assets::BrickLayout::Sequence(
            assets::BrickSequence {
                bricks: vec!["1.brick.ron".to_string(), "2.brick.ron".to_string()],
                origin: Vec3::ZERO,
                arrangement: assets::BrickArrangement::Grid {
                    width: 2, height: 2, gap: Vec2::new(0.2, 0.1)
                },
                size: Vec3::splat(1.0)
            }
        ),
        expected: vec![
            assets::BrickPlacement {
                brick: "1.brick.ron".to_string(),
                size: Vec3::splat(1.0),
                position: Vec3::ZERO,
            },
            assets::BrickPlacement {
                brick: "2.brick.ron".to_string(),
                size: Vec3::splat(1.0),
                position: Vec3::new(1.2, 0.0, 0.0),
            },
            assets::BrickPlacement {
                brick: "1.brick.ron".to_string(),
                size: Vec3::splat(1.0),
                position: Vec3::new(0.0, 1.1, 0.0),
            },
            assets::BrickPlacement {
                brick: "2.brick.ron".to_string(),
                size: Vec3::splat(1.0),
                position: Vec3::new(1.2, 1.1, 0.0),
            }
        ]};
    "grid sequence returns multiple placements in a grid shape"
)]
#[test_case(
    PlacementTestCase {
        layout: assets::BrickLayout::Sequence(
            assets::BrickSequence {
                bricks: vec!["1.brick.ron".to_string(), "2.brick.ron".to_string()],
                origin: Vec3::ZERO,
                arrangement: assets::BrickArrangement::Grid {
                    width: 2, height: 2, gap: Vec2::ZERO
                },
                size: Vec3::ZERO
            }
        ),
        expected: vec![
            assets::BrickPlacement {
                brick: "1.brick.ron".to_string(),
                ..default()
            },
            assets::BrickPlacement {
                brick: "2.brick.ron".to_string(),
                ..default()
            },
            assets::BrickPlacement {
                brick: "1.brick.ron".to_string(),
                ..default()
            },
            assets::BrickPlacement {
                brick: "2.brick.ron".to_string(),
                ..default()
            }],
        };
    "grid sequence repeats bricks when width * height > number of bricks"
)]
#[test_case(
    PlacementTestCase {
        layout: assets::BrickLayout::Sequence(
            assets::BrickSequence {
                bricks: vec![],
                origin: Vec3::ZERO,
                arrangement: assets::BrickArrangement::Grid {
                    width: 2, height: 2, gap: Vec2::ZERO
                },
                size: Vec3::ZERO
            }
        ),
        expected: vec![]
    };
    "grid sequence returns empty when no bricks given"
)]
#[test_case(
    PlacementTestCase {
        layout: assets::BrickLayout::Sequence(
            assets::BrickSequence {
                bricks: vec!["1.brick.ron".to_string()],
                origin: Vec3::ZERO,
                arrangement: assets::BrickArrangement::Grid {
                    width: 0, height: 0, gap: Vec2::ZERO
                },
                size: Vec3::ZERO
            }
        ),
        expected: vec![]
    };
    "grid sequence returns empty when 0 width and height given"
)]
#[test_case(
    PlacementTestCase {
        layout: assets::BrickLayout::Sequence(
            assets::BrickSequence {
                bricks: vec![],
                origin: Vec3::ZERO,
                arrangement: assets::BrickArrangement::Grid {
                    width: 2, height: 2, gap: Vec2::ZERO
                },
                size: Vec3::ZERO
            }
        ),
        expected: vec![]
    };
    "grid sequence returns empty when no bricks given"
)]
fn test_layout_to_placements_generates_expected_placements(case: PlacementTestCase) {
    assert_eq!(
        case.layout
            .placements()
            .collect::<Vec<assets::BrickPlacement>>(),
        case.expected
    );
}
