#![allow(dead_code)]

use std::{slice::Iter, usize};

pub struct SparseSet<T> {
    dense_data: Vec<T>,
    dense_ids: Vec<usize>,
    sparse: Vec<usize>,
    active_elements: usize,
}

impl<T> SparseSet<T> {
    pub fn new(max_entities: usize) -> Self {
        SparseSet {
            dense_data: Vec::new(),
            dense_ids: Vec::new(),
            sparse: vec![usize::MAX; max_entities],
            active_elements: 0,
        }
    }

    pub fn insert(&mut self, entity_id: usize, component: T) {
        if self.contains(entity_id) {
            // overwrite if needed
            let dense_index = self.sparse[entity_id];
            self.dense_data[dense_index] = component;
        } else {
            // add to end of dense array
            self.dense_data.push(component);
            self.dense_ids.push(entity_id);

            // point sparse to new data
            // let dense_index = self.active_elements;
            self.sparse[entity_id] = self.active_elements;
            self.active_elements += 1;
        }
    }

    pub fn remove(&mut self, entity_id: usize) {
        if self.contains(entity_id) {
            // if the data is present - implies at least one element
            let dense_index = self.sparse[entity_id];
            let last_index = self.active_elements - 1;

            // swap and pop
            self.dense_data.swap(dense_index, last_index);
            self.dense_ids.swap(dense_index, last_index);

            let swapped_entity = self.dense_ids[dense_index];
            self.sparse[swapped_entity] = dense_index;

            self.sparse[entity_id] = usize::MAX;

            self.dense_data.pop();
            self.dense_ids.pop();
            self.active_elements -= 1;
        }
    }

    pub fn get(&self, entity_id: usize) -> Option<&T> {
        let dense_index = *self.sparse.get(entity_id)?;
        if dense_index != usize::MAX {
            Some(&self.dense_data[dense_index])
        } else {
            None
        }
    }

    pub fn contains(&self, entity_id: usize) -> bool {
        self.sparse
            .get(entity_id)
            .map_or(false, |&index| index != usize::MAX)
    }

    pub fn iter(&'_ self) -> Iter<'_, T> {
        self.dense_data.iter()
    }
}

// should add tests here
