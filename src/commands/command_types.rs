use crate::{
    codec::{decode::RespValue, resp_types::{BulkString, Resp, RespArray}}, commands::response_builder::{AssignError, EncodingError}, datastore::logic::List
};
use std::time::Duration;

//when adding commands be sure to check everywhere
#[derive(Debug, PartialEq)]
/// global enum holding all redis commands
pub enum CommandType {
    //special connect sent by redis-cli
    ConnCommand,
    ConnDocs,
    //
    Set,
    Get,
    Ping,
    Echo,
    Lpush,
    Rpush,
    LRange,
    None,
}
//must add here too
/// array containing names of commands. 
/// 
/// Used for matching
pub const COMMANDS: [&[u8]; 9] = [CONN_COMMAND,CONN_DOCS,SET,GET,PING,ECHO,LPUSH,RPUSH,LRANGE];

pub const CONN_COMMAND: &[u8] = "COMMAND".as_bytes();
#[derive(Debug)]
/// redis-cli init command. purpose unknown for now
pub struct ConnCommand;

pub const CONN_DOCS: &[u8] = "DOCS".as_bytes();
#[derive(Debug)]
/// redis-cli init command. purpose unknown for now
pub struct ConnDocs;

pub const SET: &[u8] = "SET".as_bytes();
#[derive(Debug)]
/// redis command for setting a key and singular value. 
/// 
/// does not support lists
pub struct Set<'a> {
    key: &'a BulkString,
    value: &'a BulkString,
    args: Option<SubCommand>,
}

impl<'a> Set<'a> {
    pub fn new(key: &'a BulkString, value: &'a BulkString) -> Self {
        Self { key, value, args: None }
    }

    /// new ```Set``` object with explicit ```SubCommand``` object
    pub fn new_with_args(key: &'a BulkString, value: &'a BulkString, args: SubCommand) -> Self {
        Self { key, value, args: Some(args) }
    }

    /// returns clone of key
    pub fn key_owned(&self) -> BulkString {
        self.key.to_owned()
    }

    /// returns clone of value
    pub fn value_owned(&self) -> BulkString {
        self.value.to_owned()
    }

    /// builds a ```Set``` from a ```RespArray```
    pub fn from_array(array: &'a RespArray) -> Result<Self, AssignError> {
        if !matches!(array.len(), 3 | 5) {return Err(AssignError::InvalidStructure);}
        let key_val = array.subslice((1,2)).unwrap();
        if let (RespValue::BlkStr(key), RespValue::BlkStr(val)) = (&key_val[0], &key_val[1]) {
            if let Some(args) = array.subslice((3,4)) {
                let subcmd = handle_subcommands(args)?;
                return Ok(Self::new_with_args(key, val, subcmd));
            }
            return Ok(Self::new(key, val));
        } else {
            return Err(AssignError::InvalidEncoding(EncodingError::WrongRespType))
        }
    }

    /// helper function to create a cloned ```RespArray```
    pub fn clone_to_array(&self) -> RespArray {
        RespArray::from_vec(vec![
            RespValue::BlkStr(self.key.clone()), 
            RespValue::BlkStr(self.value.clone())
            ]
        )
    }

    /// get expiration time from ```Set```
    pub fn time_from_args(&self) -> Option<Duration> {
        if let Some(subcmd) = &self.args {
            match subcmd {
                SubCommand::EX(ex) => Some(ex.duration()),
                SubCommand::PX(px) => Some(px.duration()),
            }
        } else {
            None
        }
    }
}

pub const GET: &[u8] = "GET".as_bytes();
#[derive(Debug)]
/// redis command for reading from a key
/// 
/// does not support lists
pub struct Get<'a> {
    key: &'a BulkString,
}

impl<'a> Get<'a> {
    pub fn new(key: &'a BulkString) -> Self {
        Self { key }
    }

    /// returns key
    pub fn key(&self) -> &'a BulkString {
        self.key
    }

    /// builds a ```Get``` from a ```RespArray```
    pub fn from_array(array: &'a RespArray) -> Result<Self, AssignError> {
        if array.len() != 2 { return Err(AssignError::InvalidStructure) }
		match array.get(1).unwrap() {
			RespValue::BlkStr(str) => Ok(Self::new(str)),
			_ => Err(AssignError::InvalidEncoding(EncodingError::WrongRespType)),
		}
    }
}

pub const PING: &[u8] = "PING".as_bytes();
#[derive(Debug)]
/// redis command to test client-server conn
pub struct Ping;

pub const ECHO: &[u8] = "ECHO".as_bytes();
#[derive(Debug)]
/// redis command to receive input message
pub struct Echo<'a> {
    msg: &'a BulkString,
}

impl<'a> Echo<'a> {
    pub fn new(msg: &'a BulkString) -> Self {
        Echo { msg }
    }

    /// builds a ```Echo``` from a ```RespArray```
    pub fn from_array(array: &'a RespArray) -> Result<Self, AssignError> {
        //get echo from array and ensure its right structure
		if array.len() != 2 { return Err(AssignError::InvalidStructure) }
		match array.get(1).unwrap() {
			RespValue::BlkStr(str) => Ok(Self::new(str)),
			_ => Err(AssignError::InvalidEncoding(EncodingError::WrongRespType)),
		}
    }

    /// clone message for owned ```BulkString```
    pub fn clone_to_blkstr(self) -> BulkString {
        self.msg.clone()
    }
}

pub const LPUSH: &[u8] = "LPUSH".as_bytes();
#[derive(Debug)]
/// redis command for front list pushing
/// 
/// supports appending
pub struct Lpush<'a> {
    list: &'a BulkString,
    elements: Vec<RespValue>,
    args: Option<SubCommand>,
}

impl<'a> Lpush<'a> {
    pub fn new(list: &'a BulkString, elements: Vec<RespValue>) -> Self {
        Self { list, elements, args: None }
    }

    /// new ```Lpush``` with explicit ```SubCommand```
    pub fn new_with_args(list: &'a BulkString, elements: Vec<RespValue>, args: SubCommand) -> Self {
        Self { list, elements, args: Some(args) }
    }

    /// returns length of elements
    pub fn len(&self) -> usize {
        self.elements.len()
    }

    /// checks if elements are empty
    /// 
    /// returns ```true``` if empty
    pub fn is_empty(&self) -> bool {
        self.elements.is_empty()
    }

    /// builds a ```Lpush``` from a ```RespArray```
    pub fn from_array(array: &'a RespArray) -> Result<Self, AssignError> {
        if array.len() < 3 { return Err(AssignError::InvalidStructure); }
        if let Some(list_and_el) = array.subslice((1,array.len()-1)) {
            if let RespValue::BlkStr(list) = &list_and_el[0] {
                //Get first element : name of key (list key in this case)
                //Iterate through remaining items and check for invalid encoding
                Ok(Self::new(
                    list, 
                    list_and_el[1..].iter()
                    .map(|element| match element {
                        RespValue::BlkStr(_) => Ok(element.to_owned()),
                        RespValue::SmplStr(_) => Ok(element.to_owned()),
                        _ => Err(AssignError::InvalidEncoding(EncodingError::WrongRespType))
                    }).collect::<Result<Vec<_>, AssignError>>()?
                ))
            } else {
                return Err(AssignError::InvalidEncoding(EncodingError::WrongRespType));
            }
        } else {
            return Err(AssignError::InvalidStructure);
        }
    }

    /// returns list key 
    pub fn list_name(&self) -> &'a BulkString {
        self.list
    }

    /// returns element at index 
    /// 
    /// returns ```None``` if index is out of bounds
    pub fn element(&self, index: usize) -> Option<RespValue> {
        if let Some(element) = self.elements.get(index) {
            Some(element.to_owned())
        } else { None }
    }

    /// consuming object for owned elements vector
    pub fn elements_into(self) -> Vec<RespValue> {
        self.elements
    }

    /// returns expiration of object if it exists
    /// 
    /// returns ```None``` if it does not
    pub fn time_from_args(&self) -> Option<Duration> {
        if let Some(subcmd) = &self.args {
            match subcmd {
                SubCommand::EX(ex) => Some(ex.duration()),
                SubCommand::PX(px) => Some(px.duration()),
            }
        } else {
            None
        }
    }
}

pub const RPUSH: &[u8] = "RPUSH".as_bytes();
#[derive(Debug)]
/// redis command for back list pushing
/// 
/// supports appending
pub struct Rpush<'a> {
    list: &'a BulkString,
    elements: Vec<RespValue>,
    args: Option<SubCommand>
}

impl<'a> Rpush<'a> {
    pub fn new(list: &'a BulkString, elements: Vec<RespValue>) -> Self {
        Self { list, elements, args: None }
    }

    /// new ```Rpush``` with explicit ```SubCommand```
    pub fn new_with_args(list: &'a BulkString, elements: Vec<RespValue>, args: SubCommand) -> Self {
        Self { list, elements, args: Some(args) }
    }

    /// returns length of elements
    pub fn len(&self) -> usize {
        self.elements.len()
    }

    /// checks if elements are empty
    /// 
    /// returns ```true``` if empty
    pub fn is_empty(&self) -> bool {
        self.elements.is_empty()
    }

    /// builds a ```Rpush``` from a ```RespArray```
    pub fn from_array(array: &'a RespArray) -> Result<Self, AssignError> {
        if array.len() < 3 { return Err(AssignError::InvalidStructure); }
        if let Some(list_and_el) = array.subslice((1,array.len()-1)) {
            if let RespValue::BlkStr(list) = &list_and_el[0] {
                Ok(Self::new(
                    list, 
                    list_and_el[1..].iter()
                    .map(|element| match element {
                        RespValue::BlkStr(_) => Ok(element.to_owned()),
                        RespValue::SmplStr(_) => Ok(element.to_owned()),
                        _ => Err(AssignError::InvalidEncoding(EncodingError::WrongRespType))
                    }).collect::<Result<Vec<_>, AssignError>>()?
                ))
            } else {
                return Err(AssignError::InvalidEncoding(EncodingError::WrongRespType));
            }
        } else {
            return Err(AssignError::InvalidStructure);
        }
    }

    /// returns list key 
    pub fn list_name(&self) -> &'a BulkString {
        self.list
    }

    /// returns element at index 
    /// 
    /// returns ```None``` if index is out of bounds
    pub fn element(&self, index: usize) -> Option<RespValue> {
        if let Some(element) = self.elements.get(index) {
            Some(element.to_owned())
        } else { None }
    }

    /// consuming object for owned elements vector
    pub fn elements_into(self) -> Vec<RespValue> {
        self.elements
    }

    /// returns expiration of object if it exists
    /// 
    /// returns ```None``` if it does not
    pub fn time_from_args(&self) -> Option<Duration> {
        if let Some(subcmd) = &self.args {
            match subcmd {
                SubCommand::EX(ex) => Some(ex.duration()),
                SubCommand::PX(px) => Some(px.duration()),
            }
        } else {
            None
        }
    }
}

pub const LRANGE: &[u8] = "LRANGE".as_bytes();
#[derive(Debug)]
/// redis command to read elements of a list
/// 
/// does not support singular non-list values
pub struct LRange<'a> {
    key: &'a BulkString,
    range: (isize, isize),
}

impl<'a> LRange<'a> {
    pub fn new(key: &'a BulkString, range: (isize,isize)) -> Self {
        Self { key, range }
    }

    /// returns key
    pub fn key(&self) -> &'a BulkString {
        self.key
    }

    /// returns range
    pub fn range(&self) -> (isize, isize) {
        self.range
    }

    /// builds ```LRange``` from ```RespArray```
    pub fn from_array(array: &'a RespArray) -> Result<Self, AssignError> {
        if array.len() < 4 { return Err(AssignError::InvalidStructure); }
        if let Some(key_and_range) = array.subslice((1,3)) {
            let range = match (&key_and_range[1], &key_and_range[2]) {
                (RespValue::Int(lower), RespValue::Int(upper)) => {
                    match (isize::try_from(*lower), isize::try_from(*upper)) {
                        (Ok(low), Ok(upp)) => { (low, upp) },
                        _ => { return Err(AssignError::IntegerOverflow); }
                    }
                },
                (RespValue::BlkStr(lower_str), RespValue::BlkStr(upper_str)) => {
                    match (&lower_str.parse::<isize>(), &upper_str.parse::<isize>()) {
                        (Ok(lower), Ok(upper)) => {(*lower, *upper)},
                        _ => { return Err(AssignError::InvalidEncoding(EncodingError::NotANumber)); },
                    }
                },
                (RespValue::SmplStr(lower_str), RespValue::SmplStr(upper_str)) => {
                    match (&lower_str.parse::<isize>(), &upper_str.parse::<isize>()) {
                        (Ok(lower), Ok(upper)) => {(*lower, *upper)},
                        _ => { return Err(AssignError::InvalidEncoding(EncodingError::NotANumber)); },
                    }
                },
                _ => { return Err(AssignError::InvalidEncoding(EncodingError::WrongRespType)); },
            };
            if let RespValue::BlkStr(key) = &key_and_range[0] {
                return Ok(Self::new(key, range));
            } else {
                return Err(AssignError::InvalidEncoding(EncodingError::WrongRespType));
            }
        } else {
            return Err(AssignError::InvalidStructure);
        }
    }

    /// normalize range for negative indeces
    /// 
    /// #Example:
    /// 
    /// ```
    /// let list_length: usize = 7;
    /// let before_norm = lr.range;
    /// lr.normalize(list_length);
    /// let after_norm = lr.range;
    /// //range before normalization is (1,-2)
    /// //range after normalization is (1,5)
    /// assert_eq!(before_norm, (1,-2));
    /// assert_eq!(after_norm, (1,5));
    /// ```
    pub fn normalize(&mut self, list_len: usize) -> Result<(), AssignError> {
        match isize::try_from(list_len) {
            Ok(len) => {
                if self.range.0 < 0 { self.range.0 += len; }
                if self.range.1 < 0 {
                    self.range.1 += len;
                }
                
                if self.range.0 < 0 {
                    self.range.0 = 0;
                }

                if self.range.1 >= len {
                    self.range.1 = len - 1;
                }
            },
            Err(_) => { return Err(AssignError::IntegerOverflow) },
        };
        Ok(())
    }

    /// normalize range and validate range
    pub fn is_valid_range(&mut self, list_len: usize) -> Result<bool, AssignError> {
        self.normalize(list_len)?;
        if (self.range.0 < 0 || self.range.1 < 0) 
            || 
            (self.range.0 > self.range.1) 
            || 
            ((self.range.0 as usize) >= list_len || (self.range.1 as usize) >= list_len)
        {return Ok(false);}

        Ok(true)
    }
}

#[derive(Debug, PartialEq)]
/// enum for redis subcommands
pub enum SubCommand {
    //associated to SET
    EX(Ex),
    PX(Px),
    //
}
//must add here too
/// array containing names
/// 
/// used for matching
pub const SUBCOMMANDS: [&[u8]; 2] = [EX, PX];

pub const EX: &[u8] = "EX".as_bytes();
#[derive(Debug, PartialEq)]
/// redis subcommand to set explicit key expiration in seconds
pub struct Ex {
    duration: Duration,
}

impl Ex {
    pub fn new(secs: u64) -> Self {
        Self { duration: Duration::from_secs(secs) }
    }

    /// returns duration
    pub fn duration(&self) -> Duration {
        self.duration
    }
}

pub const PX: &[u8] = "PX".as_bytes();
#[derive(Debug, PartialEq)]
/// redis subcommand to set explicit key expiration in milliseconds
pub struct Px {
    duration: Duration,
}

impl Px {
    pub fn new(millis: u64) -> Self {
        Self { duration: Duration::from_millis(millis) }
    }

    /// returns duration
    pub fn duration(&self) -> Duration {
        self.duration
    }
}

/// function to handle subcommands
/// 
/// #Examples : 
/// 
/// ```SET username bingus123 EX 100``` -> ```Ok(SubCommand::EX(Ex{duration}))```
/// 
/// ```SET username bingus123 ZX 100``` -> ```Err(UnknownCommand)```
fn handle_subcommands(args: &[RespValue]) -> Result<SubCommand, AssignError> {
    let [name, value] = args else {
        return Err(AssignError::InvalidStructure);
    };

    let name = match name {
        RespValue::BlkStr(s) => s.data(),
        RespValue::SmplStr(s) => s.data(),
        _ => {
            return Err(AssignError::InvalidEncoding(
                EncodingError::WrongRespType,
            ));
        }
    };

    // matching names, needs to be updated
    if !matches!(name, EX | PX) {
        return Err(AssignError::UnknownCommand);
    }

    let duration = value
        .parse::<u64>()
        .map_err(|_| AssignError::InvalidEncoding(EncodingError::NotANumber))?;

    match name {
        EX => Ok(SubCommand::EX(Ex::new(duration))),
        PX => Ok(SubCommand::PX(Px::new(duration))),
        _ => Err(AssignError::UnknownCommand),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalization() -> Result<(), AssignError> {
        let empty = BulkString::new(b"");
        let mut lr = LRange::new(&empty, (1,-2));
        lr.normalize(7)?;
        println!("({},{})", lr.range.0, lr.range.1);
        assert_eq!(lr.range, (1,5));
        Ok(())
    }
}
