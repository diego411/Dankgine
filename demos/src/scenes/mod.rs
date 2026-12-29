mod attractor;
mod billiards;
mod mixed_sizes;
mod picture;
mod stress;
mod tumbler;

use crate::world::World;
use dankgine::geometry::vector::Vec2;

pub trait Scene {
    fn setup(&mut self, world: &mut World);

    /// Called once per frame, before the engine advances the bodies.
    fn before_step(&mut self, world: &mut World);

    fn step(&mut self, world: &mut World) {
        world.step();
    }

    /// Top left and bottom right corner if the stage is not the round container.
    fn table(&self) -> Option<(Vec2, Vec2)> {
        None
    }

    fn aim_line(&self, _world: &World) -> Option<(Vec2, Vec2)> {
        None
    }
}

#[cfg(test)]
pub const IDS: [&str; 6] = [
    "picture",
    "mixed-sizes",
    "tumbler",
    "attractor",
    "billiards",
    "stress",
];

pub fn by_id(id: &str) -> Option<Box<dyn Scene>> {
    Some(match id {
        "picture" => Box::new(picture::Picture),
        "mixed-sizes" => Box::new(mixed_sizes::MixedSizes::default()),
        "tumbler" => Box::new(tumbler::Tumbler),
        "attractor" => Box::new(attractor::Attractor::default()),
        "billiards" => Box::new(billiards::Billiards),
        "stress" => Box::new(stress::Stress),
        _ => return None,
    })
}
