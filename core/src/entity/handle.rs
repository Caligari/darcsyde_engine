use std::fmt::Debug;

pub type EntityId = u32;
pub type EntityVersion = u16;

#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct EntityHandle {
    index: EntityId,
    version: EntityVersion,
}

#[allow(dead_code)]
impl EntityHandle {
    pub fn new(index: EntityId) -> Self {
        Self::new_ver(index, 0)
    }

    pub fn new_ver(index: EntityId, version: EntityVersion) -> Self {
        EntityHandle { index, version }
    }

    pub fn index(&self) -> usize {
        self.index as usize
    }

    pub fn version(&self) -> EntityVersion {
        self.version
    }
}

impl Debug for EntityHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Entity[{}/{}]", self.index, self.version)
    }
}
