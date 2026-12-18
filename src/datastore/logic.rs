use std::{collections::HashMap, hash::Hash};

pub struct Container<T, E> {
    storage: HashMap<T, E>
}

impl<T: Hash + Eq, E: Hash + Eq> Container<T, E> {
    pub fn new() -> Self {
        Self { storage: HashMap::new() }
    }

    pub fn init(capacity: usize) -> Self {
        Self { storage: HashMap::with_capacity(capacity) }
    }

    pub fn read(&self, k: &T) -> Option<&E> {
        self.storage.get(k)
    }

    pub fn write(&mut self, k: T, v: E) {
        self.storage.insert(k, v);
    }
}