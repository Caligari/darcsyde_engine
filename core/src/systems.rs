use std::ops::Deref;

use crate::{Resource, world::World};

/// Something which can be passed to a System function as a parameter
#[allow(dead_code)]
pub trait SystemParameter {
    type Item<'a>; // what the function will use

    fn retrieve(world: &World) -> Self::Item<'_>;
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

impl<T: Resource> SystemParameter for ReadOnlyResource<'_, T> {
    type Item<'a> = &'a T;

    fn retrieve(world: &World) -> Self::Item<'_> {
        // should return an Err?
        world
            .get_resource::<T>()
            .expect("requested resource does not exist")
    }
}

// A System function
#[allow(dead_code)]
pub trait System: Send + Sync + 'static {
    fn run(&mut self, world: &World);
}

// impl<F, Param> System for F
// where
//     Param: SystemParameter,
//     F: FnMut(Param::Item<'_>) + Send + Sync,
// {
//     fn run(&mut self, world: &World) {
//         // fetch data
//         let data = Param::retrieve(world);

//         // call functtion
//         (self)(data);
//     }
// }
