use crate::{
    commands::{response_builder::{AssignError}}, 
    codec::{decode::{RespValue}, resp_types::{BulkString, RespArray}}
};

//when adding commands be sure to check everywhere
#[derive(Debug, PartialEq)]
pub enum CommandType {
    //special connect sent by redis-cli
    ConnCommand,
    ConnDocs,
    //
    Set,
    Get,
    Ping,
    Echo,
    None,
}
//must add here too
pub const COMMANDS: [&[u8]; 6] = [CONN_COMMAND,CONN_DOCS,SET,GET,PING,ECHO];

pub const CONN_COMMAND: &[u8] = "COMMAND".as_bytes();
#[derive(Debug)]
pub struct ConnCommand;

pub const CONN_DOCS: &[u8] = "DOCS".as_bytes();
#[derive(Debug)]
pub struct ConnDocs;

pub const SET: &[u8] = "SET".as_bytes();
#[derive(Debug)]
pub struct Set<'a> {
    key: &'a BulkString,
    value: &'a BulkString,
}

impl<'a> Set<'a> {
    pub fn new(key: &'a BulkString, value: &'a BulkString) -> Self {
        Self { key, value }
    }

    pub fn key_owned(&self) -> BulkString {
        self.key.to_owned()
    }

    pub fn value_owned(&self) -> BulkString {
        self.value.to_owned()
    }

    pub fn from_array(array: &'a RespArray) -> Result<Self, AssignError> {
        if array.len() != 3 {return Err(AssignError::InvalidStructure);}
        let key_val = array.subslice((1,2)).unwrap();
        if let (RespValue::BlkStr(key), RespValue::BlkStr(val)) = (&key_val[0], &key_val[1]) {
            return Ok(Self::new(key, val));
        } else {
            return Err(AssignError::InvalidEncoding)
        }
    }

    pub fn clone_to_array(&self) -> RespArray {
        RespArray::from_vec(vec![
            RespValue::BlkStr(self.key.clone()), 
            RespValue::BlkStr(self.value.clone())
            ]
        )
    }
}

pub const GET: &[u8] = "GET".as_bytes();
#[derive(Debug)]
pub struct Get<'a> {
    key: &'a BulkString,
}

impl<'a> Get<'a> {
    pub fn new(key: &'a BulkString) -> Self {
        Self { key }
    }

    pub fn key(&self) -> &'a BulkString {
        self.key
    }

    pub fn from_array(array: &'a RespArray) -> Result<Self, AssignError> {
        if array.len() != 2 { return Err(AssignError::InvalidStructure) }
		match array.get(1).unwrap() {
			RespValue::BlkStr(str) => Ok(Self::new(str)),
			_ => Err(AssignError::InvalidEncoding),
		}
    }
}

pub const PING: &[u8] = "PING".as_bytes();
#[derive(Debug)]
pub struct Ping;

pub const ECHO: &[u8] = "ECHO".as_bytes();
#[derive(Debug)]
pub struct Echo<'a> {
    msg: &'a BulkString,
}

impl<'a> Echo<'a> {
    pub fn new(msg: &'a BulkString) -> Self {
        Echo { msg }
    }

    pub fn from_array(array: &'a RespArray) -> Result<Self, AssignError> {
        //get echo from array and ensure its right structure
		if array.len() != 2 { return Err(AssignError::InvalidStructure) }
		match array.get(1).unwrap() {
			RespValue::BlkStr(str) => Ok(Self::new(str)),
			_ => Err(AssignError::InvalidEncoding),
		}
    }

    pub fn clone_to_blkstr(self) -> BulkString {
        self.msg.clone()
    }
}
