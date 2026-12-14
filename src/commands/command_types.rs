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
    Ping,
    Echo,
    None,
}
//must add here too
pub const COMMANDS: [&[u8]; 4] = [CONN_COMMAND, CONN_DOCS,PING,ECHO];

pub const CONN_COMMAND: &[u8] = "COMMAND".as_bytes();
#[derive(Debug)]
pub struct ConnCommand;

pub const CONN_DOCS: &[u8] = "DOCS".as_bytes();
#[derive(Debug)]
pub struct ConnDocs;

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

    pub fn data_clone(self) -> BulkString {
        self.msg.clone()
    }
}
