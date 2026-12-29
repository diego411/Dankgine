use super::Scene;
use crate::world::{clamp_length, World, DT};
use dankgine::core::solver::CONTAINER_CENTER;
use dankgine::geometry::vector::Vec2;
use std::f32::consts::TAU;

const COLORS: [u32; 4] = [0xe8e4d9, 0xf4b942, 0xf26b3a, 0x7d8cc4];
const RINGS: usize = 14;
const INNER_RING: f32 = 70.0;
const RING_SPACING: f32 = 14.0;
const RADIUS: f32 = 4.5;
const ORBIT_SPEED: f32 = 220.0;
/// Inside this distance the pull no longer grows.
const CORE: f32 = 40.0;

/// How fast a displaced body heads back, per unit of distance and at most.
const RETURN_RATE: f32 = 4.0;
const MAX_RETURN_SPEED: f32 = 400.0;
/// Share of the difference to the wanted velocity that is corrected per frame.
const STEERING: f32 = 0.15;
/// Frames after letting go until the steering has its full strength. Starting
/// gently looks natural, but staying gentle would leave bodies jammed.
const RAMP_FRAMES: u32 = 250;

struct Orbit {
    distance: f32,
    start_angle: f32,
}

impl Orbit {
    /// Position and velocity on the undisturbed orbit.
    fn at(&self, seconds: f32) -> (Vec2, Vec2) {
        let angle = (self.start_angle + seconds * ORBIT_SPEED / self.distance) % TAU;
        let direction = Vec2::new(angle.cos(), angle.sin());
        (
            CONTAINER_CENTER + direction * self.distance,
            Vec2::new(-direction.y, direction.x) * ORBIT_SPEED,
        )
    }
}

/// A disk of bodies orbiting a point, without any global gravity.
///
/// Colored by sector: inner bodies need less time for an orbit, so the sectors
/// wind up into spiral arms. After a disturbance the bodies would never find
/// back into this order by themselves, so they are steered to their orbits.
#[derive(Default)]
pub struct Attractor {
    orbits: Vec<Orbit>,
    /// Last frame in which the pointer pulled at the disk
    disturbed_at: u32,
}

impl Scene for Attractor {
    fn setup(&mut self, world: &mut World) {
        world.solver.gravity = Vec2::new(0.0, 0.0);
        for ring in 0..RINGS {
            let distance = INNER_RING + ring as f32 * RING_SPACING;
            let count = (TAU * distance / (RADIUS * 4.0)) as usize;
            for i in 0..count {
                let orbit = Orbit {
                    distance,
                    start_angle: i as f32 / count as f32 * TAU,
                };
                let (position, velocity) = orbit.at(0.0);
                world.spawn(position, velocity, RADIUS, COLORS[i * COLORS.len() / count]);
                self.orbits.push(orbit);
            }
        }
    }

    fn before_step(&mut self, world: &mut World) {
        let center = world.pointer.unwrap_or(CONTAINER_CENTER);
        let seconds = world.frame as f32 * DT;
        if world.pointer.is_some() {
            self.disturbed_at = world.frame;
        }
        let calm_frames = world.frame - self.disturbed_at;
        let strength = (calm_frames as f32 / RAMP_FRAMES as f32).min(1.0);
        for (index, orbit) in self.orbits.iter().enumerate() {
            let position = world.bodies[index].current_position;
            if world.pointer.is_none() {
                let (target, orbit_velocity) = orbit.at(seconds);
                let back = clamp_length(
                    (target - position) * RETURN_RATE,
                    MAX_RETURN_SPEED * strength,
                );
                let velocity = world.velocity(index);
                let correction = (orbit_velocity + back - velocity) * (STEERING * strength);
                world.set_velocity(index, velocity + correction);
            }

            let to_center = center - position;
            let distance = to_center.length();
            if distance > 0.0 {
                // v^2 / r keeps a body with ORBIT_SPEED on a circle at any r
                let pull = ORBIT_SPEED * ORBIT_SPEED / distance.max(CORE);
                world.accelerate(index, to_center * (pull / distance));
            }
        }
    }
}
