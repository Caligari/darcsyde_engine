#![allow(unused_imports)]

mod allocator;
mod handle;
mod storage;

pub use allocator::EntityAllocator;
pub use handle::EntityHandle;
pub use storage::{ComponentStorage, ResourceStorage, Storage};

#[cfg(test)]
mod tests {
    use crate::entity::EntityAllocator;

    #[test]
    fn allocator_test_1() {
        let mut allocator = EntityAllocator::new();

        let player = allocator.allocate();
        // println!("Player: {:?}", player);

        assert!(allocator.is_alive(player));
        assert_eq!(player.index(), 0);
        assert_eq!(player.version(), 0);

        let _de = allocator.deallocate(player);
        // println!("deallocated: {}", de);

        assert!(!allocator.is_alive(player));
        assert_eq!(player.index(), 0);
        assert_eq!(player.version(), 0);

        let enemy = allocator.allocate();
        // println!("Enemy: {:?}", enemy);

        // if allocator.is_alive(player) {
        //     println!("UNEXPECTED Player now alive!");
        // } else {
        //     println!("Player still dead while Ememy alive");
        // }

        assert!(allocator.is_alive(enemy));
        assert_eq!(enemy.index(), 0);
        assert_eq!(enemy.version(), 1);

        assert!(!allocator.is_alive(player));
        assert_eq!(player.index(), 0);
        assert_eq!(player.version(), 0);
    }
}
