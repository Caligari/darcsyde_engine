use std::{
    collections::{HashMap, HashSet, VecDeque},
    hash::Hash,
};

use anyhow::{Result, anyhow};

#[allow(dead_code)]
pub struct DependencyGraph<T>
where
    T: Hash + Eq + Clone,
{
    outgoing: HashMap<T, Vec<T>>,  // system, systems that depend on it
    in_degrees: HashMap<T, usize>, // how many dependencies system is waiting on
    all_systems: HashSet<T>,       // all systems
}

#[allow(dead_code)]
impl<T: Hash + Eq + Clone> DependencyGraph<T> {
    pub fn new() -> Self {
        DependencyGraph {
            outgoing: HashMap::new(),
            in_degrees: HashMap::new(),
            all_systems: HashSet::new(),
        }
    }

    pub fn add_dependency(&mut self, before: T, after: T) {
        self.add_system(&before);
        self.add_system(&after);

        // before must be in outgoing as it was just added above
        self.outgoing.get_mut(&before).unwrap().push(after.clone());

        // after must be in in_degrees as it was just added, above
        *self.in_degrees.get_mut(&after).unwrap() += 1;
    }

    pub fn build_schedule(&mut self) -> Result<Vec<Vec<T>>> {
        let mut schedule = Vec::new();

        let mut queue: VecDeque<T> = self
            .in_degrees
            .iter()
            .filter(|(_, degree)| **degree == 0)
            .map(|(id, _)| id.clone())
            .collect();
        let mut processed_count = 0;

        while !queue.is_empty() {
            let mut current_stage = Vec::new();

            // drain current queue - all nodes are independent and can run in parallel
            let stage_size = queue.len();
            for _ in 0..stage_size {
                let node = queue.pop_front().unwrap();
                current_stage.push(node.clone());
                processed_count += 1;

                if let Some(neighbors) = self.outgoing.get(&node) {
                    for neighbor in neighbors {
                        let degree = self.in_degrees.get_mut(neighbor).unwrap();
                        *degree -= 1;

                        if *degree == 0 {
                            queue.push_back(neighbor.clone());
                        }
                    }
                }
            }

            schedule.push(current_stage);
        }

        // cycle detection
        if processed_count != self.all_systems.len() {
            Err(anyhow!("DependencyGraph cycle detected in passed systems"))
        } else {
            Ok(schedule)
        }
    }

    fn add_system(&mut self, system: &T) {
        self.all_systems.insert(system.clone());
        self.in_degrees.entry(system.clone()).or_insert(0);
        self.outgoing.entry(system.clone()).or_insert(Vec::new());
    }
}

#[cfg(test)]
mod tests {
    use anyhow::Result;

    use crate::dependency_graph::DependencyGraph;

    #[test]
    fn graph_test_1() -> Result<()> {
        let mut graph: DependencyGraph<&str> = DependencyGraph::new();

        graph.add_dependency("Input", "Physics");
        graph.add_dependency("Input", "AI");

        graph.add_dependency("Physics", "Sound");
        graph.add_dependency("Physics", "Render");

        graph.add_dependency("AI", "Render");

        match graph.build_schedule() {
            Ok(stages) => {
                for (i, stage) in stages.iter().enumerate() {
                    println!("Stage {i}: {:?}", stage);
                }
            }
            Err(e) => {
                println!("Error: {e}");
                return Err(e);
            }
        }

        Ok(())
    }

    #[test]
    fn graph_test_2() -> Result<()> {
        let mut graph = DependencyGraph::new();

        #[derive(Debug, Clone, PartialEq, Eq, Hash)]
        enum Systems {
            Physics,
            Input,
            Ai,
            Render,
            Sound,
        }

        use Systems::*;

        graph.add_dependency(Input, Physics);
        graph.add_dependency(Input, Ai);

        graph.add_dependency(Physics, Sound);
        graph.add_dependency(Physics, Render);

        graph.add_dependency(Ai, Render);

        match graph.build_schedule() {
            Ok(stages) => {
                for (i, stage) in stages.iter().enumerate() {
                    println!("Stage {i}: {:?}", stage);
                }
            }
            Err(e) => {
                println!("Error: {e}");
                return Err(e);
            }
        }

        Ok(())
    }
}
