use std::vec::Drain;

use log::{debug, info};

use crate::events::EngineEvent;

const INITIAL_BUS_CAPACITY: usize = 128;

#[allow(dead_code)]
pub struct EventBus {
    event_queue: Vec<EngineEvent>,
}

#[allow(dead_code)]
impl EventBus {
    pub fn new() -> Self {
        // Pre-allocate to avoid excess resizing on first use
        info!("creating event bus with initial capacity: {INITIAL_BUS_CAPACITY}");
        EventBus {
            event_queue: Vec::with_capacity(INITIAL_BUS_CAPACITY),
        }
    }

    pub fn push(&mut self, event: EngineEvent) {
        debug!("adding {event} to event bus");
        self.event_queue.push(event);
    }

    /// Clears the queue and returns an iteractor over the existing events
    /// Call will then have ownership over the events
    #[allow(mismatched_lifetime_syntaxes)]
    pub fn poll(&mut self) -> Drain<EngineEvent> {
        if !self.event_queue.is_empty() {
            debug!("polling event bus with {} events", self.event_queue.len());
        }
        self.event_queue.drain(..)
    }
}
