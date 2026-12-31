// Keep recently unloaded chunks so the packer can preserve their last block states.
use horizon_client::chunk::Chunk;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::sync::Arc;

pub type ChunkSnapshot = (i32, i32, Arc<Chunk>);
const LIMIT: usize = 512;

thread_local! {
    static UNLOADING: RefCell<VecDeque<(String, ChunkSnapshot)>> = const { RefCell::new(VecDeque::new()) };
}

pub fn push(world: String, snapshot: ChunkSnapshot) {
    UNLOADING.with_borrow_mut(|list| {
        if list.len() == LIMIT {
            list.pop_front();
        }
        list.push_back((world, snapshot));
    });
}

pub fn take() -> VecDeque<(String, ChunkSnapshot)> {
    UNLOADING.with_borrow_mut(std::mem::take)
}
