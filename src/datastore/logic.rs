use std::collections::HashMap;

pub struct Container<T, E> {
    storage: HashMap<T, E>
}

impl<T, E> Container<T, E> {
    pub fn new() -> Self {
        Self { storage: HashMap::new() }
    }
}