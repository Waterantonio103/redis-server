use std::{collections::HashMap, hash::Hash, time::Instant};

use crate::codec::decode::RespValue;

#[derive(Debug)]
pub struct Entry {
    value: RespValue,
    expires: Option<Instant>,
}

impl Entry {
    pub fn new(value: RespValue, expiration: Option<Instant>) -> Self {
        Self { value, expires: expiration }
    }

    pub fn value(&self) -> RespValue {
        self.value.to_owned()
    }

    pub fn is_expired(&self) -> bool {
        if let Some(deadline) = self.expires { return Instant::now() >= deadline; }
        else { return false; }
    }
}

#[derive(Debug)]
pub struct Datastore<T> {
    entries: HashMap<T, Entry>
}

impl<T: Hash + Eq> Datastore<T> {
    pub fn new() -> Self {
        Self { entries: HashMap::new() }
    }

    pub fn init(capacity: usize) -> Self {
        Self { entries: HashMap::with_capacity(capacity) }
    }

    pub fn read(&self, k: &T) -> Option<&Entry> {
        self.entries.get(k)
    }

    pub fn write(&mut self, k: T, v: Entry) {
        self.entries.insert(k, v);
    }
}