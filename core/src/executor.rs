#![allow(dead_code)]

#[allow(unused_imports)]
use rayon::prelude::*;
use util::DependencyGraph;

use crate::{systems::System, world::World};

pub type Scheduler = DependencyGraph<dyn System>;
pub type RunSchedule = Vec<Vec<Box<dyn System>>>;

pub struct Executor {
    schedule: RunSchedule, // stages, each is a list of systems
}

impl Executor {
    pub fn new(schedule: RunSchedule) -> Self {
        Executor { schedule }
    }

    pub fn run(&mut self, world: &mut World) {
        // take each stage in turn
        for stage in &mut self.schedule {
            // use scope to make sure each stage is complete before continuing
            rayon::scope(|sc| {
                for system in stage {
                    // spawn a task for each system, sharing World as it is Sync
                    sc.spawn(|_| {
                        system.run(world);
                    });
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use std::any::Any;
    use std::thread;

    use crate::{Resource, executor::Scheduler, systems::ReadOnlyResource, world::World};

    // --------
    // Data
    struct GameTime {
        delta_seconds: f32,
    }
    impl Resource for GameTime {
        fn as_any(&self) -> &dyn Any {
            self
        }

        fn as_any_mut(&mut self) -> &mut dyn Any {
            self
        }
    }

    struct PlayerScore {
        value: i32,
    }
    impl Resource for PlayerScore {
        fn as_any(&self) -> &dyn Any {
            self
        }

        fn as_any_mut(&mut self) -> &mut dyn Any {
            self
        }
    }

    // ---------
    // Systems
    fn print_time(time: ReadOnlyResource<GameTime>) {
        println!(
            "system running on thread {:?}: delta time is {}",
            thread::current().id(),
            time.delta_seconds,
        );
    }

    fn print_score(score: ReadOnlyResource<PlayerScore>) {
        println!(
            "system running on thread {:?}: player score is {}",
            thread::current().id(),
            score.value,
        );
    }

    #[test]
    fn run_test_1() {
        let mut world = World::new();

        world.register_add_resource::<GameTime>(GameTime {
            delta_seconds: 0.016,
        });
        world.register_add_resource::<PlayerScore>(PlayerScore { value: 100 });

        // let scheduler = Scheduler::new();
    }
}
