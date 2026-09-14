use std::{any::TypeId, collections::HashMap, u16};

use log::error;

use crate::{
    Component, Resource,
    entity::{ComponentStorage, EntityAllocator, EntityHandle, ResourceStorage, Storage},
};

pub struct World {
    allocator: EntityAllocator,
    components: HashMap<TypeId, Box<dyn Storage>>,
    resources: HashMap<TypeId, Box<dyn Storage>>,
}

#[allow(dead_code)]
impl World {
    pub fn new() -> Self {
        World {
            allocator: EntityAllocator::new(),
            components: HashMap::new(),
            resources: HashMap::new(),
        }
    }

    pub fn spawn(&mut self) -> EntityHandle {
        self.allocator.allocate()
    }

    pub fn despawn(&mut self, entity: EntityHandle) {
        self.allocator.deallocate(entity);
        // !! needs to also clear the components for the entity
    }

    pub fn register_component<T: Component>(&mut self) {
        let type_id = TypeId::of::<T>();
        let max_size = u16::MAX as usize;
        self.components
            .insert(type_id, Box::new(ComponentStorage::<T>::new(max_size)));
    }

    pub fn register_resource<T: Resource>(&mut self) {
        let type_id = TypeId::of::<T>();
        self.resources
            .insert(type_id, Box::new(ResourceStorage::<T>::default()));
    }

    pub fn register_add_resource<T: Resource>(&mut self, resource: T) {
        let type_id = TypeId::of::<T>();
        self.resources
            .insert(type_id, Box::new(ResourceStorage::<T>::new(resource)));
    }

    // !! should return result?
    pub fn add_component<T: Component>(&mut self, entity: EntityHandle, component: T) {
        // ensure entity is valid
        if self.allocator.is_alive(entity) {
            let type_id = TypeId::of::<T>();

            if let Some(storage_box) = self.components.get_mut(&type_id) {
                if let Some(storage) = storage_box
                    .as_any_mut()
                    .downcast_mut::<ComponentStorage<T>>()
                {
                    storage.insert(entity.index(), component);
                } else {
                    error!("storage error: type mismatch, with {:?}", entity)
                }
            } else {
                error!(
                    "component not registered, use register_component on World (for {:?}",
                    entity
                )
            };
        } else {
            error!("requested component add to dead entity: {:?}", entity);
        }
    }

    pub fn add_resource<T: Resource>(&mut self, resource: T) {
        let type_id = TypeId::of::<T>();

        if let Some(storage_box) = self.resources.get_mut(&type_id) {
            if let Some(storage) = storage_box
                .as_any_mut()
                .downcast_mut::<ResourceStorage<T>>()
            {
                storage.insert(resource);
            } else {
                error!("storage error: type mismatch, with resource {:?}", type_id);
            }
        } else {
            error!(
                "component not registered, use register_resource on World (for resource {:?}",
                type_id
            );
        };
    }

    pub fn get_storage<T: Component>(&self) -> Option<&ComponentStorage<T>> {
        let type_id = TypeId::of::<T>();
        self.components
            .get(&type_id)
            .and_then(|boxed| boxed.as_any().downcast_ref::<ComponentStorage<T>>())
    }

    pub fn get_resource<T: Resource>(&self) -> Option<&T> {
        let type_id = TypeId::of::<T>();
        self.resources
            .get(&type_id)
            .and_then(|boxed| boxed.as_any().downcast_ref::<T>())
    }
}

#[cfg(test)]
mod tests {
    use crate::{Component, world::World};

    struct Position {
        x: f32,
        y: f32,
    }
    impl Component for Position {}
    struct Velocity {
        dx: f32,
        dy: f32,
    }
    impl Component for Velocity {}

    #[test]
    fn simple_world_1() {
        let mut world = World::new();

        world.register_component::<Position>();
        world.register_component::<Velocity>();

        let ball = world.spawn();
        world.add_component(ball, Position { x: 0.0, y: 0.0 });
        world.add_component(ball, Velocity { dx: 1.0, dy: 1.0 });

        let tree = world.spawn();
        world.add_component(tree, Position { x: 50.0, y: 50.0 });

        println!("running system...");

        let positions = world.get_storage::<Position>().unwrap();
        let velocities = world.get_storage::<Velocity>().unwrap();

        for (index, maybe_pos) in positions.data.iter().enumerate() {
            if let Some(pos) = maybe_pos {
                if let Some(Some(vel)) = velocities.data.get(index) {
                    let new_pos = Position {
                        x: pos.x + vel.dx,
                        y: pos.y + vel.dy,
                    };
                    println!("{:?} moved to {}, {}", index, new_pos.x, new_pos.y);
                } else {
                    println!("{:?} is static at {}, {}", index, pos.x, pos.y);
                }
            }
        }
    }
}
