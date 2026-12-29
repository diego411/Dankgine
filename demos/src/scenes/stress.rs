use super::Scene;
use crate::world::World;
use dankgine::geometry::vector::Vec2;

const BODY_COUNT: usize = 5000;
const RADIUS: f32 = 3.2;
const BODIES_PER_ROW: usize = 50;
const COLORS: [u32; 5] = [0xf26b3a, 0xf4b942, 0xe8e4d9, 0x4fa3a5, 0x7d8cc4];

/// Keeps adding bodies to compare the broad phases under load.
pub struct Stress;

impl Scene for Stress {
    fn setup(&mut self, _world: &mut World) {}

    fn before_step(&mut self, world: &mut World) {
        if world.bodies.len() < BODY_COUNT {
            for i in 0..BODIES_PER_ROW {
                let x = 300.0 + (i as f32 - (BODIES_PER_ROW - 1) as f32 / 2.0) * 7.0;
                let color = COLORS[i * COLORS.len() / BODIES_PER_ROW];
                world.spawn(Vec2::new(x, 60.0), Vec2::new(0.0, 500.0), RADIUS, color);
            }
        }
        world.stir();
    }
}
