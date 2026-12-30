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

    /// allocate 'capacity' to Hashmap, based on T and Entry
    pub fn init(capacity: usize) -> Self {
        Self { entries: HashMap::with_capacity(capacity) }
    }

    /// read immutably, performing lazy expiration check
    pub fn read(&self, k: &T) -> Option<&Entry> {
        match self.entries.get(k) {
            Some(entry) => {
                if entry.is_expired() { return None; }
                return Some(entry);
            },
            None => { return None; }
        }
    }

    /// read mutably, performing lazy expiration check
    pub fn read_mut(&mut self, k: &T) -> Option<&mut Entry> {
        match self.entries.get_mut(k) {
            Some(entry) => {
                if entry.is_expired() { 
                    return None; 
                }
                return Some(entry);
            },
            None => { return None; }
        }
    }

    /// drop key and value @ key
    pub fn destroy(&mut self, key: &T) {
        self.entries.remove(key);
    }

    /// write key and value to datastore hashmap
    pub fn write(&mut self, k: T, v: Entry) {
        self.entries.insert(k, v);
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum EntryType {
    RV(RespValue),
    LS(List<RespValue>),
}

impl EntryType {
    /// simple respvalue entry
    pub fn new_single_val(value: RespValue) -> Self {
        Self::RV(value)
    }

    /// list entry
    pub fn new_with_list(list: List<RespValue>) -> Self {
        Self::LS(list)
    }
}

#[derive(Debug, PartialEq)]
pub struct Entry {
    value: EntryType,
    expires: Option<Instant>,
}

impl Entry {
    pub fn new(value: EntryType, expiration: Option<Instant>) -> Self {
        Self { value, expires: expiration }
    }

    /// get value of entry, performs cloning
    pub fn value(&self) -> EntryType {
        self.value.to_owned()
    }

    /// get mutable value of entry
    pub fn value_mut(&mut self) -> &mut EntryType {
        &mut self.value
    }

    /// expiration check of entry
    pub fn is_expired(&self) -> bool {
        if let Some(deadline) = self.expires { return Instant::now() >= deadline; }
        else { return false; }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct List<T: Debug> {
    elements: VecDeque<T>,
    len: usize,
}

impl<T: Debug> List<T> {
    pub fn new(elements: VecDeque<T>) -> Self {
        Self { len: elements.len(), elements }
    }

    /// returns the length of the VecDeque<T> in the List object
    pub fn len(&self) -> usize {
        self.len
    }

    /// returns length of the VecDeque<T> in the List object as desired type
    /// 
    /// #Examples:
    /// 
    /// ```
    /// assert_eq!(list.try_len::<isize>(), Ok(10_isize));
    /// assert_eq!(list.try_len::<String>(), Err(_));
    /// ```
    pub fn try_len<E: TryFrom<usize>>(&self) -> Result<E, E::Error> {
        E::try_from(self.len)
    }

    /// updates the length of List object based on length of VecDeque<T>
    pub fn update_len(&mut self) {
        self.len = self.elements.len()
    }

    /// read List element at 'index', returning None if no element is present at 'index'
    pub fn read(&self, index: usize) -> Option<&T> {
        self.elements.get(index)
    }

    /// returns an iterator over 'range' , 'range' is non inclusive
    pub fn read_range(&self, range: (usize, usize)) -> std::collections::vec_deque::Iter<'_, T> {
        self.elements.range(range.0..range.1)
    }

    /// push element to front of VecDeque<T>
    /// 
    /// #Examples:
    /// 
    /// ```
    /// let list = List::new(vecd![RespValue::Int(1), RespValue::Int(2)]);
    /// list.lpush(RespValue::Int(0));
    /// assert_eq!(list.entries, vecd![RespValue::Int(0), RespValue::Int(1), RespValue::Int(2)]);
    /// ```
    pub fn lpush(&mut self, element: T) {
        self.elements.push_front(element);
        self.len += 1;
    }

    /// push element to back of VecDeque<T>
    /// 
    /// #Examples:
    /// 
    /// ```
    /// let list = List::new(vecd![RespValue::Int(1), RespValue::Int(2)]);
    /// list.rpush(RespValue::Int(3));
    /// assert_eq!(list.entries, vecd![RespValue::Int(1), RespValue::Int(2), RespValue::Int(3)]);
    /// ```
    pub fn rpush(&mut self, element: T) {
        self.elements.push_back(element);
        self.len += 1;
    }

    /// append elements to front of VecDeque<T> in reverse order
    /// 
    /// #Examples:
    /// 
    /// ```
    /// let list = List::new(vecd![RespValue::Int(2), RespValue::Int(3)]);
    /// list.l_append(vec![RespValue::Int(1), RespValue::Int(0)]);
    /// assert_eq!(list.entries, vecd![RespValue::Int(0), RespValue::Int(1), RespValue::Int(2), RespValue::Int(3)]);
    /// ```
    pub fn l_append(&mut self, elements: Vec<T>) {
        elements.into_iter().for_each(|element| self.lpush(element));
    }

    /// append elements to back of VecDeque<T>
    /// 
    /// #Examples:
    /// 
    /// ```
    /// let list = List::new(vecd![RespValue::Int(0), RespValue::Int(1)]);
    /// list.r_append(vec![RespValue::Int(2), RespValue::Int(3)]);
    /// assert_eq!(list.entries, vecd![RespValue::Int(0), RespValue::Int(1), RespValue::Int(2), RespValue::Int(3)]);
    /// ```
    pub fn r_append(&mut self, elements: Vec<T>) {
        self.elements.append(&mut VecDeque::from(elements));
        self.update_len();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_datastore() {
        let username_key = RespValue::BlkStr(crate::codec::resp_types::BulkString::new(b"username"));
        let list_key = RespValue::BlkStr(crate::codec::resp_types::BulkString::new(b"list"));
        let mut ds: Datastore<RespValue> = Datastore::init(10);
        ds.write(
            username_key.clone(),
            Entry::new(EntryType::RV(RespValue::BlkStr(crate::codec::resp_types::BulkString::new(b"Waterantonio103"))), None)
        );
        ds.write(
            list_key.clone(), 
            Entry::new(
                EntryType::LS(List::new(VecDeque::new())), 
                Some(Instant::now() + std::time::Duration::from_millis(100))
            )
        );
        assert_eq!(ds.read(&username_key), Some(&Entry::new(EntryType::RV(RespValue::BlkStr(crate::codec::resp_types::BulkString::new(b"Waterantonio103"))), None)));
        std::thread::sleep(std::time::Duration::from_millis(100));
        assert_eq!(ds.read(&list_key), None);
    }

    #[test]
    fn test_entry_expiration() {
        let lifetime = std::time::Duration::from_millis(100);
        let entry = Entry::new(
            EntryType::RV(RespValue::Int(0)), 
            Some(Instant::now() + lifetime)
        );
        std::thread::sleep(std::time::Duration::from_millis(50));
        assert!(!entry.is_expired());
        std::thread::sleep(std::time::Duration::from_millis(51));
        assert!(entry.is_expired());
    }

    #[test]
    fn test_list_operations() {
        let mut elements = VecDeque::new();
        elements.push_back(RespValue::Int(0));
        elements.push_back(RespValue::Int(1));
        elements.push_back(RespValue::Int(2));
        elements.push_back(RespValue::Int(3));
        let init_len = &elements.len();

        let mut list = List::new(elements);

        assert_eq!(list.len(), *init_len);
        assert_eq!(list.try_len(), Ok(*init_len));
        assert_eq!(list.read(0), Some(&RespValue::Int(0)));
        assert_eq!(
            list.read_range((0,3)).map(|el| el.to_owned()).collect::<Vec<RespValue>>(), 
            &[RespValue::Int(0), RespValue::Int(1), RespValue::Int(2)]
        );

        list.lpush(RespValue::Int(-1));
        assert_eq!(list.read(0), Some(&RespValue::Int(-1)));
        list.rpush(RespValue::Int(4));
        list.update_len();
        assert_eq!(list.read((list.len())-1), Some(&RespValue::Int(4)));

        list.l_append(vec![RespValue::Int(-2), RespValue::Int(-3)]);
        assert_eq!(
            list.read_range((0,3)).map(|el| el.to_owned()).collect::<Vec<RespValue>>(), 
            &[RespValue::Int(-3), RespValue::Int(-2), RespValue::Int(-1)]
        );
        list.r_append(vec![RespValue::Int(5), RespValue::Int(6)]);
        list.update_len();
        assert_eq!(
            list.read_range(((list.len())-3,list.len())).map(|el| el.to_owned()).collect::<Vec<RespValue>>(), 
            &[RespValue::Int(4), RespValue::Int(5), RespValue::Int(6)]
        );

        println!("{:?}", list);
    }
}