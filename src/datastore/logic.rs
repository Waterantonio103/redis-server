use std::{collections::{HashMap, VecDeque}, fmt::Debug, hash::Hash, time::Instant};

use crate::codec::decode::RespValue;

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
        match self.entries.get(k) {
            Some(entry) => {
                if entry.is_expired() { return None; }
                return Some(entry);
            },
            None => { return None; }
        }
    }

    pub fn read_mut(&mut self, k: &T) -> Option<&mut Entry> {
        match self.entries.get_mut(k) {
            Some(entry) => {
                if entry.is_expired() { return None; }
                return Some(entry);
            },
            None => { return None; }
        }
    }

    pub fn write(&mut self, k: T, v: Entry) {
        self.entries.insert(k, v);
    }
}

#[derive(Debug, Clone)]
pub enum EntryType {
    RV(RespValue),
    LS(List<RespValue>),
}

impl EntryType {
    pub fn new_single_val(value: RespValue) -> Self {
        Self::RV(value)
    }

    pub fn new_with_list(list: List<RespValue>) -> Self {
        Self::LS(list)
    }
}

#[derive(Debug)]
pub struct Entry {
    value: EntryType,
    expires: Option<Instant>,
}

impl Entry {
    pub fn new(value: EntryType, expiration: Option<Instant>) -> Self {
        Self { value, expires: expiration }
    }

    pub fn value(&self) -> EntryType {
        self.value.to_owned()
    }

    pub fn value_mut(&mut self) -> &mut EntryType {
        &mut self.value
    }

    pub fn is_expired(&self) -> bool {
        if let Some(deadline) = self.expires { return Instant::now() >= deadline; }
        else { return false; }
    }
}

#[derive(Debug, Clone)]
pub struct List<T: Debug> {
    elements: VecDeque<T>,
    len: usize,
}

impl<T: Debug> List<T> {
    pub fn new(elements: VecDeque<T>) -> Self {
        Self { len: elements.len(), elements }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn try_len<E: TryFrom<usize>>(&self) -> Result<E, E::Error> {
        E::try_from(self.len)
    }

    pub fn update_len(&mut self) {
        self.len = self.elements.len()
    }

    pub fn read(&self, index: usize) -> Option<&T> {
        self.elements.get(index)
    }

    /// non inclusive range
    pub fn read_range(&self, range: (usize, usize)) -> std::collections::vec_deque::Iter<'_, T> {
        self.elements.range(range.0..range.1)
    }

    pub fn lpush(&mut self, element: T) {
        self.elements.push_front(element);
        self.len += 1;
    }

    pub fn rpush(&mut self, element: T) {
        self.elements.push_back(element);
        self.len += 1;
    }

    pub fn l_append(&mut self, elements: Vec<T>) {
        elements.into_iter().rev().for_each(|element| self.lpush(element));
    }

    pub fn r_append(&mut self, elements: Vec<T>) {
        self.elements.append(&mut VecDeque::from(elements));
        self.update_len();
    }
}