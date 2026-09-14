use std::collections::VecDeque;

use crate::entity::{
    EntityHandle,
    handle::{EntityId, EntityVersion},
};

#[allow(dead_code)]
pub struct EntityAllocator {
    entries: Vec<AllocatorEntry>,
    free: VecDeque<usize>,
}

#[allow(dead_code)]
impl EntityAllocator {
    pub fn new() -> Self {
        EntityAllocator {
            entries: Vec::new(),
            free: VecDeque::new(),
        }
    }

    pub fn allocate(&mut self) -> EntityHandle {
        if let Some(index) = self.free.pop_front() {
            let entry = &mut self.entries[index as usize];
            entry.is_alive = true;
            // note: current_version is incremented on deallocate
            EntityHandle::new_ver(index as EntityId, entry.current_version)
        } else {
            let index = self.entries.len() as EntityId;
            self.entries.push(AllocatorEntry::new());
            EntityHandle::new(index)
        }
    }

    pub fn deallocate(&mut self, entity: EntityHandle) -> bool {
        if !self.is_alive(entity) {
            // already dead
            false
        } else {
            // do the work
            let index = entity.index();
            self.entries[index].is_alive = false;
            self.entries[index].current_version += 1; // increment version
            self.free.push_back(index);
            true
        }
    }

    pub fn is_alive(&self, entity: EntityHandle) -> bool {
        if entity.index() >= self.entries.len() {
            false
        } else {
            let entry = &self.entries[entity.index()];
            entry.is_alive && entry.current_version == entity.version()
        }
    }
}

// =================
// AllocatorEntry
//
#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
struct AllocatorEntry {
    current_version: EntityVersion,
    is_alive: bool,
}

impl AllocatorEntry {
    pub fn new() -> Self {
        AllocatorEntry {
            current_version: 0,
            is_alive: true,
        }
    }
}
