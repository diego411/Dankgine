use super::Scene;
use crate::world::World;
use dankgine::core::solver::CONTAINER_CENTER;
use dankgine::geometry::vector::Vec2;

const RADIUS: f32 = 9.0;
const SPACING: f32 = RADIUS * 2.0 + 1.0;
const COLORS: [u32; 2] = [0xf4b942, 0x4fa3a5];
const GRAVITY: f32 = 1000.0;

/// Gravity points at the pointer, so moving it around mixes the two layers.
pub struct Tumbler;

impl Scene for Tumbler {
    fn setup(&mut self, world: &mut World) {
        for row in 0..14 {
            for column in 0..26 {
                let x = 300.0 + (column as f32 - 12.5) * SPACING;
                let y = 290.0 + row as f32 * SPACING;
                let from_center = Vec2::new(x - 300.0, y - 300.0).length();
                if from_center < 300.0 - RADIUS {
                    let color = COLORS[usize::from(row >= 6)];
                    world.spawn(Vec2::new(x, y), Vec2::new(0.0, 0.0), RADIUS, color);
                }
            }
        }
    }

    fn before_step(&mut self, world: &mut World) {
        let Some(pointer) = world.hover else { return };
        let direction = pointer - CONTAINER_CENTER;
        let distance = direction.length();
        if distance > 0.0 {
            world.solver.gravity = direction * (GRAVITY / distance);
        }
    }
}
