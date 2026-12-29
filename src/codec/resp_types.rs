//associated resp types

use std::str::FromStr;

use winnow::error::ContextError;

use crate::codec::decode::RespValue;

pub trait Resp {
    fn data(&self) -> &[u8];
}

//enum for parsing errors when converting blkstr's and smplstr's
#[derive(Debug)]
pub enum ParseError<E> {
    Utf8(std::str::Utf8Error),
    Value(E),
    InvalidStructure
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RespArray {
    data: Vec<RespValue>,
    length: usize,
}

impl RespArray {
    //add logic to check length is correct, be sure to do this everywhere son
    pub fn new(data: &[RespValue]) -> Self {
        Self { data: data.to_vec(), length: data.len() }
    }

    pub fn empty() -> Self {
        Self { data: Vec::with_capacity(0), length: 0 }
    }

    pub fn from_vec(data: Vec<RespValue>) -> Self {
        Self { length: data.len(), data }
    }

    pub fn iter(&self) -> impl Iterator<Item = &RespValue> {
        self.data.iter()
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn get(&self, index: usize) -> Option<&RespValue> {
        self.data.get(index)
    }

    /// Get subslice of RespArray type , range is inclusive
    /// 
    /// #Example:
    ///
    /// ```
    /// let array: RespArray = RespArray::new(&[
    ///     RespValue::SmplStr(SimpleString::new(b"Hello")), 
    ///     RespValue::SmplStr(SimpleString::new(b"What's up?")),
    ///     RespValue::SmplStr(SimpleString::new(b"Bye"))
    /// ]);
    /// let without_greeting = array.subslice((1,2));
    /// assert_eq!(without_greeting, Some(&[RespValue::SmplStr(SimpleString::new(b"What's up?")),RespValue::SmplStr(SimpleString::new(b"Bye"))]));
    /// ```
    pub fn subslice(&self, range: (usize,usize)) -> Option<&[RespValue]> {
        let min = std::cmp::min(range.0, range.1);
        let max = std::cmp::max(range.0, range.1) + 1;
        if min>=self.data.len() || max>self.data.len() {return None;}
        // dbg!(&self.data[min..max]);
        Some(&self.data[min..max])
    }

    pub fn remove(&mut self, index: usize) -> Option<RespValue> {
        if index >= self.len() {return None;}
        Some(self.data.remove(index))
    }
}

impl<'a> IntoIterator for &'a RespArray {
    type Item = &'a RespValue;
    type IntoIter = std::slice::Iter<'a , RespValue>;

    fn into_iter(self) -> Self::IntoIter {
        self.data.iter()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BulkString {
    data: Vec<u8>,
    length: usize,
}

impl Resp for BulkString {
    fn data(&self) -> &[u8] {
        &self.data
    }
}

impl BulkString {
    pub fn new(data: &[u8]) -> Self {
        Self { data: data.to_vec(), length: data.len() }
    }

    pub fn data(&self) ->  &[u8] {
        &self.data
    }

    pub fn data_mut(&mut self) -> &mut [u8] {
        &mut self.data
    }

    pub fn len(&self) -> usize {
        self.length
    }

    pub fn parse<T: FromStr>(&self) -> Result<T, ParseError<T::Err>> {
        //possible errors are invalid utf8 and invalid conversion error
        str::from_utf8(&self.data).map_err(ParseError::Utf8)?.parse::<T>().map_err(ParseError::Value)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SimpleString {
    data: Vec<u8>,
}

impl Resp for SimpleString {
    fn data(&self) -> &[u8] {
        &self.data
    }
}

impl SimpleString {
    pub fn new(data: &[u8]) -> Self {
        Self { data: data.to_vec() }
    }

    pub fn data(&self) -> &[u8] {
        &self.data
    }

    pub fn parse<T: FromStr>(&self) -> Result<T, ParseError<T::Err>> {
        //possible errors are invalid utf8 and invalid conversion error
        str::from_utf8(&self.data).map_err(ParseError::Utf8)?.parse::<T>().map_err(ParseError::Value)
    }
}

#[deprecated(note="Err codes need to be worked on")]
pub const UNIMPLEMENTED: [u8; 13] = [85,110,105,109,112,108,101,109,101,110,116,101,100];

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RespError {
    code: Vec<u8>,
    msg: Vec<u8>,
}

impl RespError {
    pub fn new(code: RespErrorCode, msg: &[u8]) -> Self {
        let code = match code {
            RespErrorCode::ERR => {CODE_ERR},
            RespErrorCode::WRONGTYPE => {CODE_WRGTYPE}
        };
        Self { code: code.to_vec(), msg: msg.to_vec() }
    }

    pub fn data(&self) -> (&[u8], &[u8]) {
        (&self.code, &self.msg)
    }
}

pub const CODE_ERR: &[u8] = &[b'E',b'R',b'R'];
pub const CODE_WRGTYPE: &[u8] = &[b'W',b'R',b'O',b'N',b'G',b'T',b'Y',b'P',b'E'];

#[derive(Debug, Clone)]
pub enum RespErrorCode {
    ERR,
    WRONGTYPE,
}

impl TryFrom<&[u8]> for RespErrorCode {
    type Error = ContextError;

    fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
        match value {
            CODE_ERR => {Ok(Self::ERR)},
            CODE_WRGTYPE => {Ok(Self::WRONGTYPE)},
            _ => {Err(ContextError::new())}
        }
    }
}

