#![allow(unused)]
use std::{collections::VecDeque, time::Instant};

use crate::{
    codec::{decode::RespValue, resp_types::{BulkString, RespArray, RespError, RespErrorCode, SimpleString}}, commands::{cmd_packager::{CommandArray, CommandWrapper, pkg_resp_val}, command_types::{CommandType, Echo, Get, LRange, Lpush, Rpush, Set}, response_builder::ResponseType::*}, datastore::logic::{Datastore, Entry, EntryType, List}
};

//take original respvalue and packaged command and build based on that

/// object describing possible errors encountered when manipulating resp values
#[derive(Debug)]
pub enum AssignError {
    UnknownCommand,
    InvalidEncoding(EncodingError),
    InvalidStructure,
    IntegerOverflow,
}

/// helper object for AssignError, specifies encoding errors
#[derive(Debug)]
pub enum EncodingError {
    NotANumber,
    NotACommand,
    WrongRespType,
}   

pub const NULL: &[u8] = b"NULL";
/// helper object for Response, specifies what response is supposed to be
#[derive(Debug)]
pub enum ResponseType {
    Array,
    Bulk,
    Simple,
    Error,
    Integer,
    Null,
    None,
}

/// object used for packaging a server response.
/// 
/// not resp encoded
#[derive(Debug)]
pub struct Response {
    data: RespValue,
    response_type: ResponseType,
}

impl Response {
    // #[deprecated(note="check logic and error cases")]
    /// new Response object with implicit type
    pub fn new(data: RespValue) -> Self {
        match data {
            RespValue::Array(_) => Response { data, response_type: Array },
            RespValue::BlkStr(_) => Response { data, response_type: Bulk },
            RespValue::SmplStr(_) => Response { data, response_type: Simple },
            RespValue::Error(_) => Response { data, response_type: Error },
            RespValue::Int(_) => Response { data, response_type: Integer },
        }
        
    }

    /// new Response object with explicit type
    pub fn new_explicit(data: RespValue, response_type: ResponseType) -> Self {
        Self { data, response_type }
    }

    //temporary fn
    #[deprecated(note="temporary placeholder function -- to be replaced")]
    pub fn empty() -> Self {
        Response { data: RespValue::Int(0), response_type: ResponseType::Integer }
    }

    /// represents null bulk string : ```$-1\r\n```
    pub fn nullblk() -> Self {
        Self { data: RespValue::Int(-1), response_type: Null }
    }

    /// represents empty array : ```*0\r\n```
    pub fn empty_array() -> Self {
        Self { data: RespValue::Array(RespArray::empty()), response_type: ResponseType::Array }
    }

    /// create a response from a ```RespArray```
    pub fn from_array(input: RespArray) -> Self {
        Response::new(RespValue::Array(input))
    }

    /// create a response from a ```BulkString```
    pub fn from_blk_str(input: BulkString) -> Self {
        Response::new(RespValue::BlkStr(input))
    }

    /// create a response from a ```RespError```
    pub fn from_err(input: RespError) -> Self {
        Response::new(RespValue::Error(input))
    }

    /// create a response from a ```EntryType```
    /// 
    /// explicitely used for the redis ```GET``` command
    pub fn from_entrytype_for_get(entrytype: EntryType) -> Self {
        match entrytype {
            EntryType::RV(val) => Self::new(val),
            EntryType::LS(_) => Self::from_err(RespError::new(RespErrorCode::WRONGTYPE, b"Operation against a key holding the wrong kind of value")),
        }
    }

    /// read ```Response``` data 
    pub fn data(&self) -> &RespValue {
        &self.data
    }

    /// read ```Response``` type
    pub fn resp_type(&self) -> &ResponseType {
        &self.response_type
    }
}

/// master response builder. 
pub fn build_response(input: &RespValue, storage: &mut Datastore<BulkString>) -> Result<Vec<Response>, AssignError> {
    if let RespValue::Array(array) = input {
        let mut pkg = pkg_resp_val(input);
        correct_array_structure(&mut pkg);
        Ok(handle_cmdwrap(pkg, array, storage)?)
    } else {
        Err(AssignError::InvalidStructure)
    }
}

/// handle command cases
fn handle_cmdwrap(cmd_wrap: CommandWrapper, resp_array: &RespArray, storage: &mut Datastore<BulkString>) -> Result<Vec<Response>, AssignError> {
    let mut responses = Vec::new();
    match cmd_wrap {
        CommandWrapper::Array(inner_arr) => { responses.extend(handle_array(inner_arr, resp_array, storage)?); },
        CommandWrapper::Cmd(cmd) => {
            responses.push(handle_cmd(cmd, resp_array, 0, storage)?);
        },
        CommandWrapper::Ignore => { return Err(AssignError::InvalidEncoding(EncodingError::NotACommand)); },
    }
    Ok(responses)
}

/// handling array input by iterating and extending
fn handle_array(cmd_array: CommandArray, resp_array: &RespArray, storage: &mut Datastore<BulkString>) -> Result<Vec<Response>, AssignError> {
    let mut responses: Vec<Response> = Vec::new();
    for (location ,cmd_wrap) in cmd_array.into_iter().enumerate() {
        // dbg!(&cmd_wrap);
        match cmd_wrap {
            CommandWrapper::Array(inner_arr) => { responses.extend(handle_array(inner_arr, resp_array, storage)?); },
            CommandWrapper::Cmd(cmd) => {
                responses.push(handle_cmd(cmd, resp_array, location, storage)?);
            },
            CommandWrapper::Ignore => { return Err(AssignError::InvalidEncoding(EncodingError::NotACommand)); },
        }
    }
    Ok(responses)
}

/// logic for building responses based on command
fn handle_cmd(cmd: CommandType, resp_array: &RespArray, index: usize, storage: &mut Datastore<BulkString>) -> Result<Response, AssignError> {
    //passing the index to grab the correct unknown command since no mutable access :( 
    match cmd {
        //---
        //These are temporary and need to be edited in the future
        CommandType::ConnCommand => {return Ok(Response::new(RespValue::Array(RespArray::new(&[]))))},
        CommandType::ConnDocs => {return Ok(Response::new_explicit(RespValue::Int(0), ResponseType::None))},
        //---
        CommandType::Set => {
            match Set::from_array(resp_array) {
                Ok(set) => {
                    if let Some(duration) = set.time_from_args() {
                        storage.write(set.key_owned(), Entry::new(EntryType::RV(RespValue::BlkStr(set.value_owned())), Some(Instant::now() + duration)));
                    } else {
                        storage.write(set.key_owned(), Entry::new(EntryType::RV(RespValue::BlkStr(set.value_owned())), Option::None));
                    }
                    return Ok(Response::new(RespValue::SmplStr(SimpleString::new(b"OK"))));
                },
                Err(e) => {
                    match e {
                        AssignError::InvalidStructure => cmderror_case_wrong_num_args(resp_array, index),
                        AssignError::InvalidEncoding(e) => cmderror_case_encoding_issue(resp_array, index, e),
                        AssignError::UnknownCommand => cmderror_case_unknown_cmd(resp_array, index),
                        AssignError::IntegerOverflow => Ok(cmderror_case_int_overflow()),
                    }
                }
            }
        },
        CommandType::Get => {
            match Get::from_array(resp_array) {
                Ok(get) => {
                    if let Some(entry) = storage.read(get.key()) {
                        //cloning here
                        return Ok(Response::from_entrytype_for_get(entry.value()));
                    } else {
                        //send back null blkstr
                        return Ok(Response::nullblk());
                    }
                },
                Err(e) => {
                    cmderror_master(resp_array, index, e)
                }
            }
        },
        CommandType::Ping => {
            return Ok(Response::new(RespValue::SmplStr(SimpleString::new(b"PONG"))));
        },
        CommandType::Echo => {
            //build response type from echo
            match Echo::from_array(resp_array) {
                Ok(echo) => {
                    return Ok(Response::from_blk_str(echo.clone_to_blkstr()));
                },
                Err(e) => {
                    cmderror_master(resp_array, index, e)
                },
            }
        },
        CommandType::Lpush => {
            match Lpush::from_array(resp_array) {
                Ok(lpush) => {
                    if let Some(entry) = storage.read_mut(lpush.list_name()) {
                        //Branch corresponding to existing key, then checking if key is a list(valid), or not(invalid)
                        match entry.value_mut() {
                            EntryType::LS(list) => {
                                if lpush.is_empty() { return Ok(Response::from_err(RespError::new(RespErrorCode::ERR, b"operation against empty key"))); }
                                if lpush.len() == 1 { list.lpush(lpush.element(0).unwrap()); }
                                else { list.l_append(lpush.elements_into()); }

                                match list.try_len::<i64>() {
                                    Ok(len) => {return Ok(Response::new(RespValue::Int(len)))},
                                    Err(_) => {return Ok(Response::from_err(
                                        RespError::new(
                                            RespErrorCode::ERR, 
                                            b"integer overflow occured"
                                        )
                                    ))}
                                }
                            },
                            EntryType::RV(_) => { return Ok(Response::from_err(
                                RespError::new(
                                    RespErrorCode::WRONGTYPE, 
                                    b"operation against a key holding the wrong type of value"
                                    ))
                                ); 
                            },
                        }
                    } else {
                        //Branch corresponding to inexistent list
                        let key = lpush.list_name();
                        let mut elements = lpush.elements_into();
                        //reverse elements for prepending
                        elements.reverse();
                        storage.write(
                            key.to_owned(),
                            Entry::new(EntryType::LS(List::new(VecDeque::from(elements))), Option::None)
                        );
                        if let EntryType::LS(written_list) = storage.read(key).unwrap().value() {
                            match written_list.try_len::<i64>() {
                                Ok(len) => {return Ok(Response::new(RespValue::Int(len)))},
                                Err(_) => {return Ok(Response::from_err(
                                    RespError::new(
                                    RespErrorCode::ERR, 
                                    b"integer overflow occured"
                                    )
                                ))}
                            }
                        } else {
                            return Ok(Response::nullblk());
                        }
                    } 
                },
                Err(e) => {
                    cmderror_master(resp_array, index, e)
                }
            }
        },
        CommandType::Rpush => {
            match Rpush::from_array(resp_array) {
                Ok(rpush) => {
                    if let Some(entry) = storage.read_mut(rpush.list_name()) {
                        //Branch corresponding to existing key, then checking if key is a list(valid), or not(invalid)
                        match entry.value_mut() {
                            EntryType::LS(list) => {
                                if rpush.is_empty() { return Ok(Response::from_err(RespError::new(RespErrorCode::ERR, b"operation against empty key"))); }
                                if rpush.len() == 1 { list.rpush(rpush.element(0).unwrap()); }
                                else { list.r_append(rpush.elements_into()); }

                                match list.try_len::<i64>() {
                                    Ok(len) => {return Ok(Response::new(RespValue::Int(len)))},
                                    Err(_) => {return Ok(Response::from_err(
                                        RespError::new(
                                            RespErrorCode::ERR, 
                                            b"integer overflow occured"
                                        )
                                    ))}
                                }
                            },
                            EntryType::RV(_) => { return Ok(Response::from_err(
                                RespError::new(
                                    RespErrorCode::WRONGTYPE, 
                                    b"operation against a key holding the wrong type of value"
                                    ))
                                ); 
                            },
                        }
                    } else {
                        //Branch corresponding to inexistent list
                        let key = rpush.list_name();
                        storage.write(
                            key.to_owned(),
                            Entry::new(EntryType::LS(List::new(VecDeque::from(rpush.elements_into()))), Option::None)
                        );
                        if let EntryType::LS(written_list) = storage.read(key).unwrap().value() {
                            match written_list.try_len::<i64>() {
                                Ok(len) => {return Ok(Response::new(RespValue::Int(len)))},
                                Err(_) => {return Ok(Response::from_err(
                                    RespError::new(
                                    RespErrorCode::ERR, 
                                    b"integer overflow occured"
                                    )
                                ))}
                            }
                        } else {
                            return Ok(Response::nullblk());
                        }
                    } 
                },
                Err(e) => {
                    cmderror_master(resp_array, index, e)
                }
            }
        },
        CommandType::LRange => {
            match LRange::from_array(resp_array) {
                Ok(mut lr) => {
                    if let Some(entry) = storage.read(lr.key()) {
                        match entry.value() {
                            EntryType::LS(list) => {
                                if lr.is_valid_range(list.len())? {
                                    //isize to usize cast is infallible here since the range is guaranteed to be strictly positive
                                    let read_array = RespArray::from_vec(
                                        list.read_range(((lr.range().0 as usize), (lr.range().1 as usize + 1)))
                                            .map(|val|{val.to_owned()})
                                            .collect::<Vec<_>>()
                                    );
                                    return Ok(Response::from_array(read_array));
                                } else { return Ok(Response::empty_array()); }
                            },
                            _ => { return Ok(Response::empty_array()); }
                        };
                    } else {
                        return Ok(Response::empty_array());
                    }
                },
                Err(e) => { cmderror_master(resp_array, index, e) }
            }
        }
        CommandType::None => {
            cmderror_case_unknown_cmd(resp_array, index)
        },
    }
}

/// purpose is to correct structure based on if another array element is marked as a command when initial command does not expect it
/// 
/// #Example : ```ECHO ping``` -> gets rid of ```CommandType::Ping``` whilst keeping the ping bytes to send as a response
fn correct_array_structure(input: &mut CommandWrapper) {
    if let CommandWrapper::Array(array) = input {
        let first_element = array.first_mut();
        match first_element {
            CommandWrapper::Array(_) => { correct_array_structure(first_element); },
            CommandWrapper::Cmd(cmd) => {
                match cmd {
                    CommandType::ConnCommand => {
                        remove_trailing(array);
                    },
                    CommandType::Set => {
                        remove_trailing(array);
                    },
                    CommandType::Get => {
                        remove_trailing(array);
                    }
                    CommandType::Echo => { 
                        remove_trailing(array);
                    },
                    CommandType::Lpush => {
                        remove_trailing(array);
                    },
                    CommandType::Rpush => {
                        remove_trailing(array);
                    },
                    CommandType::LRange => {
                        remove_trailing(array);
                    }
                    _ => {},
                }
            }
            CommandWrapper::Ignore => {},
        }
    }
}

/// inner helper for removing Unnecessary commands
fn remove_trailing(array: &mut CommandArray) {
    for index in (1..array.len()).rev() {
        array.remove(index);
    } 
}

/// top level master function to handle error
/// 
/// handles:
/// ```
/// AssignError::InvalidEncoding(_)
/// ```
/// or defaults to:
/// ```
/// cmderror_case_wrong_num_args(_)
/// ```
fn cmderror_master(resp_array: &RespArray, index: usize, e: AssignError) -> Result<Response, AssignError> {
    match e {
        AssignError::InvalidEncoding(enc) => { cmderror_case_encoding_issue(resp_array, index, enc) },
        AssignError::IntegerOverflow => { Ok(cmderror_case_int_overflow()) },
        _ => { cmderror_case_wrong_num_args(resp_array, index) }
    }
}

/// handle incorrect number of args for arbitrary command
/// 
/// #Example:
/// 
/// input: GET username bingus
/// 
/// output: "wrong number of arguments for 'GET' command"
fn cmderror_case_wrong_num_args(resp_array: &RespArray, index: usize) -> Result<Response, AssignError> {
    if let Some(unknown) = resp_array.get(index) {
        let unknown_cmd = match unknown {
            RespValue::BlkStr(b) => {b.data()},
            RespValue::SmplStr(s) => {s.data()},
            _ => {return Err(AssignError::InvalidEncoding(EncodingError::WrongRespType))}
        };
        let msg = [b"wrong number of arguments for '", unknown_cmd, b"' command"].concat();
        return Ok(
            Response::from_err(RespError::new(RespErrorCode::ERR, &msg))
        )
    } else {
        return Err(AssignError::InvalidStructure);
    }
}

/// handle unknown command
/// 
/// #Example:
/// 
/// input: JSET username bingus
/// 
/// output: "unknown command 'JSET'"
fn cmderror_case_unknown_cmd(resp_array: &RespArray, index: usize) -> Result<Response, AssignError> {
    if let Some(unknown) = resp_array.get(index) {
        //get unknown entered command and add it to err msg
        let unknown_cmd = match unknown {
            RespValue::BlkStr(b) => {b.data()},
            RespValue::SmplStr(s) => {s.data()},
            _ => {return Err(AssignError::InvalidEncoding(EncodingError::WrongRespType))}
        };
        //build error message containing inputted invalid command
        let msg = [b"unknown command '", unknown_cmd, b"'"].concat();
        return Ok(
            Response::from_err(RespError::new(RespErrorCode::ERR, &msg))
        )
    } else {
        return Err(AssignError::InvalidStructure);
    }
}

/// handle special encoding error
fn cmderror_case_server_encoding_issue() -> Result<Response, AssignError> {
    //build error message containing inputted invalid command
    return Ok(
        Response::from_err(RespError::new(RespErrorCode::ERR, "server encountered encoding issue".as_bytes()))
    )
}

/// handle not a number error
/// 
/// #Example
/// 
/// input: SET username bingus PX fourteen
/// 
/// output: "argument 'PX' expects a number"
fn cmderror_case_not_a_number(resp_array: &RespArray, index: usize) -> Result<Response, AssignError> {
    if let Some(unknown) = resp_array.get(index+3) {
        //get unknown entered command and add it to err msg
        let unknown_cmd = match unknown {
            RespValue::BlkStr(b) => {b.data()},
            RespValue::SmplStr(s) => {s.data()},
            _ => {return Err(AssignError::InvalidEncoding(EncodingError::WrongRespType))}
        };
        //build error message containing inputted invalid command
        let msg = [b"argument '", unknown_cmd, b"' expects a number"].concat();
        return Ok(
            Response::from_err(RespError::new(RespErrorCode::WRONGTYPE, &msg))
        )
    } else {
        return Err(AssignError::InvalidStructure);
    }
}

/// handle integer overflow
fn cmderror_case_int_overflow() -> Response {
    Response::from_err(RespError::new(
        RespErrorCode::ERR, 
        b"integer overflow occured"
    ))
}

/// handle encoding error
/// 
/// maps to other error cases
fn cmderror_case_encoding_issue(resp_array: &RespArray, index: usize, e: EncodingError) -> Result<Response, AssignError> {
    match e {
        EncodingError::NotACommand => {cmderror_case_unknown_cmd(resp_array, index)},
        EncodingError::NotANumber => {cmderror_case_not_a_number(resp_array, index)},
        EncodingError::WrongRespType => {cmderror_case_server_encoding_issue()} 
    }
}

#[cfg(test)]
mod tests {
    use crate::{commands::command_types::{ECHO, PING}, codec::resp_types::{BulkString, RespArray}};
    use super::*;

    #[test]
    fn test_pkg() {
        let input = RespValue::Array(RespArray::new(
            &[
                RespValue::BlkStr(BulkString::new("ECHO".as_bytes())),
                RespValue::BlkStr(BulkString::new("test".as_bytes())),
            ])
        );
        let pkg = pkg_resp_val(&input);
        println!("{input:?}");
        println!("{pkg:?}");

        let should_be_empty = RespValue::Int(0);
        //this scenario handles an empty iterator by still iterating
        //probable scenario, if its None, return an error
        should_be_empty.iter().into_iter().flatten().map(|val| {
            println!("{val:?}");
        }).for_each(drop);
    }

    #[test]
    fn test_array_handler() -> Result<(), AssignError> {
        let mut storage: Datastore<BulkString> = Datastore::new();
        let cmd_array = CommandArray::new(
            vec![
                CommandWrapper::Array(CommandArray::new(
                    vec![CommandWrapper::Cmd(CommandType::Echo)]
                )), 
                CommandWrapper::Cmd(CommandType::Ping)
                ]
        );
        let resp_array = RespArray::new(
            &[
                RespValue::Array(RespArray::new(&[RespValue::BlkStr(BulkString::new(ECHO))])), 
                RespValue::BlkStr(BulkString::new(PING))
            ]
        );

        let result = handle_array(cmd_array, &resp_array, &mut storage)?;
        println!("{result:?}");
        Ok(())
    }

    #[test]
    fn test_err_building() -> Result<(), AssignError> {
        let mut storage: Datastore<BulkString> = Datastore::new();
        let input = RespArray::new(
            &[
                RespValue::BlkStr(BulkString::new(
                    b"bingus"
                ))
            ]
        );
        let output = handle_cmd(CommandType::None, &input, 0, &mut storage)?;
        println!("{output:?}");
        Ok(())
    }
}