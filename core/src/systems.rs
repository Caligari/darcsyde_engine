use std::ops::Deref;

use crate::{Resource, world::World};

/// Something which can be passed to a System function as a parameter
#[allow(dead_code)]
pub trait SystemParameter<Item> {
    // type Item<'a>; // what the function will use

    fn retrieve(world: &World) -> &Item;
}

// A Read Only Resource
#[allow(dead_code)]
pub struct ReadOnlyResource<'a, T>(pub &'a T);

impl<T> Deref for ReadOnlyResource<'_, T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T: Resource> SystemParameter<T> for ReadOnlyResource<'_, T> {
    // type Item<'a> = &'a T;

    fn retrieve(world: &World) -> &T {
        // should return an Err?
        world
            .get_resource::<T>()
            .expect("requested resource does not exist")
    }
}

// !! This is disconnected from the definitions below
pub trait System: Send + Sync {
    fn run(&mut self, world: &World);
}

// A System function
#[allow(dead_code)]
pub trait Sys<Param, Item>: Send + Sync {
    fn run(&mut self, world: &World);
}

impl<F, Param, Item> System for F
where
    Param: SystemParameter<Item>,
    F: FnMut(&Item) + Send + Sync,
    Item: Resource,
{
    fn run(&mut self, world: &World) {
        // fetch data
        let data = Param::retrieve(world);

        // call function
        (self)(data);
    }
}
