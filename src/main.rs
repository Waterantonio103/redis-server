#![allow(unused_imports)]

mod codec;
mod commands;
mod datastore;
use std::io::{self, Read, Write};
use tokio::{io::AsyncWriteExt, net::{TcpListener, TcpStream}};
use crate::{codec::{decode::{RespValue, parse}, encode::response_bytes}, commands::response_builder::{ResponseType, build_response}, datastore::logic::Datastore};
use crate::codec::resp_types::*;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    //bind server addr
    let listener = TcpListener::bind("127.0.0.1:6379").await.unwrap();
    //loop to handle client-conn
    while let Ok((mut stream, _socket)) = listener.accept().await {
        tokio::spawn(async move {
            //buffer to store inputs
            let mut buffer: [u8; 2048] = [0; 2048];
            let mut ds: Datastore<BulkString> = Datastore::init(10);
            loop {
                match stream.readable().await {
                    Ok(_) => {
                        //read input into buf
                        if let Ok(bytes_read) = stream.try_read(&mut buffer) {
                            if bytes_read == 0 { break }
                            let mut input  = &buffer[0..bytes_read];
                            match parse(&mut input) {
                                Ok(parsed) => {
                                    println!("received: {}", format_respvalue(&parsed));
                                    match build_response(&parsed, &mut ds) {
                                        Ok(responses) => {
                                            println!("responded: {}", format_responses(&responses));
                                            for response in responses {
                                                if !matches!(response.resp_type(), ResponseType::None) {
                                                    stream.write_all(&response_bytes(response)).await.unwrap();
                                                } else {
                                                    continue;
                                                }
                                            }
                                        },
                                        Err(e) => {
                                            eprintln!("from tokio inner: {e:?}");
                                            stream.write_all("+continue\r\n".as_bytes()).await.unwrap();
                                            continue;
                                        }
                                    }
                                },
                                Err(e) => { eprintln!("failed to parse input: {e}") }
                            }
                        }
                    },
                    Err(e) => {
                        eprintln!("socket error: {e}");
                    }
                }
            }
        });
    }

    Ok(())
}

fn format_respvalue(value: &RespValue) -> String {
    match value {
        RespValue::Array(arr) => {
            let mut data = String::new();
            for inner_value in arr.iter() {
                data.push_str(&&format_respvalue(inner_value));
                data.push_str(" , ");
            }
            format!("Array[{{{}}}]\n(len: {})\n", data ,arr.len())
        },
        RespValue::BlkStr(bstr) => {
            let data = match str::from_utf8(bstr.data()) {
                Ok(res) => res,
                Err(_) => "invalid utf-8!",
            };
            format!("BString[{}](len: {})", data, bstr.len())
        },
        RespValue::SmplStr(sstr) => {
            let data = match str::from_utf8(sstr.data()) {
                Ok(res) => res,
                Err(_) => "invalid utf-8!",
            };
            format!("SString[{}]", data)
        },
        RespValue::Error(err) => {
            let code = match str::from_utf8(err.data().0) {
                Ok(res) => res,
                Err(_) => "invalid utf-8!",
            };
            let msg = match str::from_utf8(err.data().1) {
                Ok(res) => res,
                Err(_) => "invalid utf-8!",
            };
            format!("Err[{}, {}]", code, msg)
        },
        RespValue::Int(i) => {
            format!("Int[{i}]")
        },
        _ => {
            "nada?".to_string()
        }
    }
}

fn format_responses(responses: &[crate::commands::response_builder::Response]) -> String {
    let mut result = String::new();
    for response in responses {
        result.push_str(&format_response(response));
        result.push_str(", ");
    }
    result
}

fn format_response(response: &crate::commands::response_builder::Response) -> String {
    let resp_type = match response.resp_type() {
        ResponseType::Array => "array",
        ResponseType::Bulk => "bstring",
        ResponseType::Simple => "sstring",
        ResponseType::Error => "error",
        ResponseType::Integer => "integer",
        ResponseType::None => "none",
        ResponseType::Null => "null"
    };
    format!("Response[{}]\n(type: {resp_type})\n", format_respvalue(response.data()))
}