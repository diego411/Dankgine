use super::Scene;
use crate::world::World;
use dankgine::core::solver::BroadPhase;
use dankgine::geometry::vector::Vec2;

const BODY_COUNT: usize = 2100;
const RADIUS: f32 = 5.0;
const BODIES_PER_ROW: usize = 14;
const FRAMES_PER_ROW: u32 = 2;

const LETTER_COLOR: u32 = 0xf4b942;
const BACKGROUND_COLOR: u32 = 0x2f5f74;

/// One digit per body in the order they are poured, `1` if it ends up in a
/// letter. Pair order differs between the broad phases and so does the pile.
const QUADTREE_LETTERS: &str = include_str!("picture_quadtree.txt");
const BRUTE_FORCE_LETTERS: &str = include_str!("picture_brute_force.txt");

/// A pour that ends up as a word.
///
/// The engine is deterministic: the same pour always ends in the same pile. So
/// the pour was simulated in advance to find out which bodies end up in a
/// letter. After changing the pour or the engine, update the files with
/// `cargo test --release bake -- --ignored`.
pub struct Picture;

impl Scene for Picture {
    fn setup(&mut self, _world: &mut World) {}

    fn before_step(&mut self, world: &mut World) {
        let letters = match world.solver.broad_phase {
            BroadPhase::BruteForce => BRUTE_FORCE_LETTERS,
            BroadPhase::QuadTree => QUADTREE_LETTERS,
        };
        pour(world, letters.as_bytes());
        world.stir();
    }
}

fn pour(world: &mut World, letters: &[u8]) {
    if world.bodies.len() >= BODY_COUNT {
        // Without any friction the pile would swing from side to side forever
        world.damp(0.95);
        return;
    }
    if !world.frame.is_multiple_of(FRAMES_PER_ROW) {
        return;
    }
    // A triangle wave from -1 to 1. Unlike sin() it is exact on every platform.
    let sway = ((world.frame % 60) as f32 / 30.0 - 1.0).abs() * 2.0 - 1.0;
    for column in 0..BODIES_PER_ROW {
        let offset = column as f32 - (BODIES_PER_ROW - 1) as f32 / 2.0;
        let color = if letters.get(world.bodies.len()) == Some(&b'1') {
            LETTER_COLOR
        } else {
            BACKGROUND_COLOR
        };
        world.spawn(
            Vec2::new(300.0 + offset * (RADIUS * 2.0 + 2.0), 40.0),
            Vec2::new(sway * 250.0, 600.0),
            RADIUS,
            color,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const REST_FRAME: u32 = 600;
    const BITMAP: [&str; 7] = [
        "####   ###  #   # #   #",
        "#   # #   # ##  # #  # ",
        "#   # #   # # # # # #  ",
        "#   # ##### #  ## ##   ",
        "#   # #   # #   # # #  ",
        "#   # #   # #   # #  # ",
        "####  #   # #   # #   #",
    ];
    const BITMAP_CENTER: Vec2 = Vec2 { x: 300.0, y: 365.0 };
    const CELL_WIDTH: f32 = 22.0;
    const CELL_HEIGHT: f32 = 29.0;

    fn is_letter(position: Vec2) -> bool {
        let column = (position.x - BITMAP_CENTER.x) / CELL_WIDTH + BITMAP[0].len() as f32 / 2.0;
        let row = (position.y - BITMAP_CENTER.y) / CELL_HEIGHT + BITMAP.len() as f32 / 2.0;
        column >= 0.0
            && row >= 0.0
            && BITMAP
                .get(row as usize)
                .and_then(|line| line.as_bytes().get(column as usize))
                == Some(&b'#')
    }

    fn letters_at_rest(broad_phase: BroadPhase) -> String {
        let mut world = World::new(broad_phase);
        while world.frame < REST_FRAME {
            pour(&mut world, &[]);
            world.step();
        }
        world
            .bodies
            .iter()
            .map(|body| {
                if is_letter(body.current_position) {
                    '1'
                } else {
                    '0'
                }
            })
            .collect()
    }

    #[test]
    #[ignore = "writes the picture files"]
    fn bake() {
        for (name, broad_phase) in [
            ("quadtree", BroadPhase::QuadTree),
            ("brute_force", BroadPhase::BruteForce),
        ] {
            let path = format!("src/scenes/picture_{name}.txt");
            std::fs::write(path, letters_at_rest(broad_phase)).unwrap();
        }
    }

    #[test]
    fn quadtree_letters_are_up_to_date() {
        assert!(letters_at_rest(BroadPhase::QuadTree) == QUADTREE_LETTERS);
    }

    #[test]
    fn brute_force_letters_are_up_to_date() {
        assert!(letters_at_rest(BroadPhase::BruteForce) == BRUTE_FORCE_LETTERS);
    }
}
