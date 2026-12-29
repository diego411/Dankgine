use super::Scene;
use crate::world::{clamp_length, World, DT};
use dankgine::geometry::vector::Vec2;

const BODY_COUNT: usize = 130;
const RADII: [f32; 7] = [10.0, 26.0, 14.0, 8.0, 40.0, 18.0, 12.0];
const COLORS: [u32; 5] = [0xf26b3a, 0xf4b942, 0x4fa3a5, 0xe8e4d9, 0x7d8cc4];
/// Far enough apart for the biggest bodies to fall side by side
const COLUMNS: [f32; 4] = [160.0, 347.0, 253.0, 440.0];
const MAX_DRAG_SPEED: f32 = 2000.0;

/// Bodies of different sizes that can be picked up and thrown.
#[derive(Default)]
pub struct MixedSizes {
    grabbed: Option<usize>,
}

impl Scene for MixedSizes {
    fn setup(&mut self, _world: &mut World) {}

    fn before_step(&mut self, world: &mut World) {
        let count = world.bodies.len();
        if count < BODY_COUNT && world.frame.is_multiple_of(2) {
            world.spawn(
                Vec2::new(COLUMNS[count % COLUMNS.len()], 90.0),
                Vec2::new(0.0, 900.0),
                RADII[count % RADII.len()],
                COLORS[count % COLORS.len()],
            );
        }

        let Some(pointer) = world.pointer else {
            self.grabbed = None;
            return;
        };
        if let Some(point) = world.pressed_at.take() {
            self.grabbed = world.body_near(point, 10.0);
        }
        if let Some(index) = self.grabbed {
            let to_pointer = pointer - world.bodies[index].current_position;
            world.set_velocity(index, clamp_length(to_pointer / DT, MAX_DRAG_SPEED));
        }
    }
}
