use crate::{
    codec::{decode::RespValue, resp_types::{BulkString, RespArray}}, commands::response_builder::{AssignError, EncodingError}
};
use std::time::Duration;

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
    args: Option<SubCommand>,
}

impl<'a> Set<'a> {
    pub fn new(key: &'a BulkString, value: &'a BulkString) -> Self {
        Self { key, value, args: None }
    }

    pub fn new_with_args(key: &'a BulkString, value: &'a BulkString, args: SubCommand) -> Self {
        Self { key, value, args: Some(args) }
    }

    pub fn key_owned(&self) -> BulkString {
        self.key.to_owned()
    }

    pub fn value_owned(&self) -> BulkString {
        self.value.to_owned()
    }

    pub fn from_array(array: &'a RespArray) -> Result<Self, AssignError> {
        if !matches!(array.len(), 3 | 5) {return Err(AssignError::InvalidStructure);}
        let key_val = array.subslice((1,2)).unwrap();
        if let (RespValue::BlkStr(key), RespValue::BlkStr(val)) = (&key_val[0], &key_val[1]) {
            if let Some(args) = array.subslice((3,4)) {
                if let RespValue::BlkStr(arg1) = &args[0] {
                    match arg1.data() {
                        EX => {
                            match &args[1].parse::<u64>() {
                                Ok(duration) => {
                                    return Ok(Self::new_with_args(key, val, SubCommand::EX(Ex::new(*duration))));
                                },
                                Err(_) => {
                                    return Err(AssignError::InvalidEncoding(EncodingError::NotANumber));
                                }
                            }
                        },
                        PX => {
                            match &args[1].parse::<u64>() {
                                Ok(duration) => {
                                    return Ok(Self::new_with_args(key, val, SubCommand::PX(Px::new(*duration))));
                                },
                                Err(_) => {
                                    return Err(AssignError::InvalidEncoding(EncodingError::NotANumber));
                                }
                            }
                        }
                        _ => { return Err(AssignError::UnknownCommand); }
                    }
                }
            }
            return Ok(Self::new(key, val));
        } else {
            return Err(AssignError::InvalidEncoding(EncodingError::WrongRespType))
        }
    }

    pub fn clone_to_array(&self) -> RespArray {
        RespArray::from_vec(vec![
            RespValue::BlkStr(self.key.clone()), 
            RespValue::BlkStr(self.value.clone())
            ]
        )
    }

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
			_ => Err(AssignError::InvalidEncoding(EncodingError::WrongRespType)),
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
			_ => Err(AssignError::InvalidEncoding(EncodingError::WrongRespType)),
		}
    }

    pub fn clone_to_blkstr(self) -> BulkString {
        self.msg.clone()
    }
}

#[derive(Debug, PartialEq)]
pub enum SubCommand {
    //associated to SET
    EX(Ex),
    PX(Px),
    //
}
//must add here too
pub const SUBCOMMANDS: [&[u8]; 2] = [EX, PX];

pub const EX: &[u8] = "EX".as_bytes();
#[derive(Debug, PartialEq)]
pub struct Ex {
    duration: Duration,
}

impl Ex {
    pub fn new(secs: u64) -> Self {
        Self { duration: Duration::from_secs(secs) }
    }

    pub fn duration(&self) -> Duration {
        self.duration
    }
}

pub const PX: &[u8] = "PX".as_bytes();
#[derive(Debug, PartialEq)]
pub struct Px {
    duration: Duration,
}

impl Px {
    pub fn new(millis: u64) -> Self {
        Self { duration: Duration::from_millis(millis) }
    }

    pub fn duration(&self) -> Duration {
        self.duration
    }
}
