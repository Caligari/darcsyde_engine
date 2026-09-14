use std::any::Any;

use util::SparseSet;

use crate::{Component, Resource};

#[allow(dead_code)]
pub trait Storage: Any + Sync {
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

#[allow(dead_code)]
pub struct ComponentStorage<T> {
    pub data: SparseSet<Option<T>>,
}

#[allow(dead_code)]
impl<T: Component> ComponentStorage<T> {
    pub fn new(max_size: usize) -> Self {
        ComponentStorage {
            data: SparseSet::new(max_size), // note max size
        }
    }

    pub fn insert(&mut self, index: usize, component: T) {
        self.data.insert(index, Some(component));
    }

    // remove? access?
}

impl<T: Component> Storage for ComponentStorage<T> {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

#[allow(dead_code)]
pub struct ResourceStorage<T> {
    pub data: Option<T>,
}

#[allow(dead_code)]
impl<T: Resource> ResourceStorage<T> {
    pub fn new(resource: T) -> Self {
        ResourceStorage {
            data: Some(resource), // note max size
        }
    }

    pub fn insert(&mut self, resource: T) {
        self.data = Some(resource);
    }

    // remove? access?
}

impl<T: Resource> Default for ResourceStorage<T> {
    fn default() -> Self {
        ResourceStorage { data: None }
    }
}

impl<T: Resource> Storage for ResourceStorage<T> {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}
