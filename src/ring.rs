//! # Bounded Zero-Bloat Ring Buffer (OJP)

use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RingBuffer<T> {
    cap: usize,
    items: VecDeque<T>,
}

impl<T> RingBuffer<T> {
    pub fn new(capacity: usize) -> Self {
        let cap = capacity.max(1);
        Self { cap, items: VecDeque::with_capacity(cap) }
    }

    pub fn push(&mut self, item: T) -> Option<T> {
        let evicted = if self.items.len() >= self.cap { self.items.pop_front() } else { None };
        self.items.push_back(item);
        evicted
    }

    pub fn recent(&self, limit: usize) -> Vec<&T> {
        let take = limit.min(self.items.len());
        self.items.iter().skip(self.items.len() - take).collect()
    }

    pub fn iter_rev(&self) -> impl Iterator<Item = &T> {
        self.items.iter().rev()
    }

    pub fn len(&self) -> usize { self.items.len() }
    pub fn is_empty(&self) -> bool { self.items.is_empty() }
    pub fn capacity(&self) -> usize { self.cap }
    pub fn clear(&mut self) { self.items.clear(); }
}
