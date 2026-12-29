//! Interactive demos for Dankgine, compiled to WebAssembly.
//!
//! All physics and scene logic lives in Rust; the page only draws circles and
//! forwards pointer input.

mod scenes;
mod world;

use dankgine::core::solver::BroadPhase;
use dankgine::geometry::vector::Vec2;
use scenes::Scene;
use wasm_bindgen::prelude::*;
use world::World;

#[wasm_bindgen]
pub struct Demo {
    scene: Box<dyn Scene>,
    world: World,
}

#[wasm_bindgen]
impl Demo {
    /// Returns `undefined` in JavaScript if there is no scene with that id.
    pub fn create(id: &str, broad_phase: &str) -> Option<Demo> {
        let mut scene = scenes::by_id(id)?;
        let mut world = World::new(parse_broad_phase(broad_phase));
        scene.setup(&mut world);
        Some(Demo { scene, world })
    }

    /// Advances the simulation by one frame of 16 ms.
    pub fn step(&mut self) {
        self.scene.before_step(&mut self.world);
        self.scene.step(&mut self.world);
    }

    /// Flat `[x, y, radius, 0xRRGGBB]` records, one per body.
    pub fn bodies(&self) -> Vec<f32> {
        self.world
            .bodies
            .iter()
            .zip(&self.world.colors)
            .flat_map(|(body, color)| {
                let position = body.current_position;
                // A 24 bit color is represented exactly by an f32.
                [position.x, position.y, body.radius, *color as f32]
            })
            .collect()
    }

    /// `[x, y]` of the current gravity.
    pub fn gravity(&self) -> Vec<f32> {
        let gravity = self.world.solver.gravity;
        vec![gravity.x, gravity.y]
    }

    /// `[from_x, from_y, to_x, to_y]` while a shot is being aimed, else empty.
    pub fn aim_line(&self) -> Vec<f32> {
        match self.scene.aim_line(&self.world) {
            Some((from, to)) => vec![from.x, from.y, to.x, to.y],
            None => Vec::new(),
        }
    }

    /// `[left, top, right, bottom]` of a rectangular stage, empty if it is round.
    pub fn table(&self) -> Vec<f32> {
        match self.scene.table() {
            Some((min, max)) => vec![min.x, min.y, max.x, max.y],
            None => Vec::new(),
        }
    }

    pub fn hover(&mut self, x: f32, y: f32) {
        self.world.hover = Some(Vec2::new(x, y));
    }

    pub fn leave(&mut self) {
        self.world.hover = None;
    }

    pub fn press(&mut self, x: f32, y: f32) {
        self.world.pressed_at = Some(Vec2::new(x, y));
        self.world.pointer = self.world.pressed_at;
    }

    pub fn drag(&mut self, x: f32, y: f32) {
        self.world.pointer = Some(Vec2::new(x, y));
    }

    pub fn release(&mut self) {
        self.world.released_at = self.world.pointer.take();
    }

    pub fn set_broad_phase(&mut self, name: &str) {
        self.world.solver.broad_phase = parse_broad_phase(name);
    }
}

fn parse_broad_phase(name: &str) -> BroadPhase {
    match name {
        "brute-force" => BroadPhase::BruteForce,
        _ => BroadPhase::QuadTree,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dankgine::core::solver::{CONTAINER_CENTER, CONTAINER_RADIUS};

    fn assert_bodies_contained(id: &str, demo: &Demo) {
        assert!(!demo.world.bodies.is_empty(), "{id} has no bodies");
        for body in &demo.world.bodies {
            let distance = (body.current_position - CONTAINER_CENTER).length();
            // Collisions are solved after the container constraint, so bodies
            // may poke out a little. NaN positions fail this check as well.
            assert!(
                distance <= CONTAINER_RADIUS + 10.0,
                "{id}: body at distance {distance}"
            );
        }
    }

    fn poke_around(id: &str) {
        let mut demo = Demo::create(id, "quadtree").unwrap();
        for frame in 0..300 {
            match frame % 40 {
                0 => demo.press(300.0, 400.0),
                // Drag far outside of the container
                10 => {
                    demo.drag(-500.0, 900.0);
                    demo.hover(-500.0, 900.0);
                }
                20 => demo.release(),
                _ => {}
            }
            demo.step();
        }
        assert_bodies_contained(id, &demo);
    }

    #[test]
    fn scenes_survive_pointer_input() {
        for id in scenes::IDS {
            poke_around(id);
        }
    }

    #[test]
    fn a_click_between_two_frames_shoots_the_cue_ball() {
        let mut demo = Demo::create("billiards", "quadtree").unwrap();
        for _ in 0..100 {
            demo.step();
        }
        let start = demo.world.bodies[0].current_position;
        demo.press(60.0, 300.0);
        demo.release();
        for _ in 0..5 {
            demo.step();
        }
        assert!(demo.world.bodies[0].current_position.x > start.x + 50.0);
    }

    #[test]
    fn attractor_recovers_after_being_disturbed() {
        let mut demo = Demo::create("attractor", "quadtree").unwrap();
        let mut calm = Demo::create("attractor", "quadtree").unwrap();
        demo.press(450.0, 200.0);
        for frame in 0..720 {
            if frame == 120 {
                demo.release();
            }
            demo.step();
            calm.step();
        }
        let back = demo
            .world
            .bodies
            .iter()
            .zip(&calm.world.bodies)
            .filter(|(a, b)| (a.current_position - b.current_position).length() < 12.0)
            .count();
        let total = demo.world.bodies.len();
        assert!(back * 100 > total * 95, "only {back} of {total} are back");
    }

    #[test]
    fn unknown_scene_is_none() {
        assert!(Demo::create("nope", "quadtree").is_none());
    }
}
