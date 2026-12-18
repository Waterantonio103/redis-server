#![allow(unused_imports)]

mod codec;
mod commands;
mod datastore;
use std::io::{self, Read, Write};
use tokio::{io::AsyncWriteExt, net::{TcpListener, TcpStream}};
use crate::{codec::{decode::{RespValue, parse}, encode::response_bytes}, commands::response_builder::{ResponseType, build_response}, datastore::logic::Container};
use crate::codec::resp_types::*;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    //bind server addr
    let listener = TcpListener::bind("127.0.0.1:6379").await.unwrap();
    
    //loop to handle client-conn
    while let Ok((mut stream, _socket)) = listener.accept().await {
        tokio::spawn(async move {
            //512 byte buffer to store inputs
            let mut buffer: [u8; 512] = [0; 512];
            let mut container: Container<BulkString, RespValue> = Container::init(10);
            loop {
                match stream.readable().await {
                    Ok(_) => {
                        //read input into buf
                        if let Ok(bytes_read) = stream.try_read(&mut buffer) {
                            if bytes_read == 0 { break }
                            let mut input  = &buffer[0..bytes_read];
                            match parse(&mut input) {
                                Ok(parsed) => {
                                    println!("{parsed:?}");
                                    match build_response(&parsed, &mut container) {
                                        Ok(responses) => {
                                            println!("{responses:?}");
                                            for response in responses {
                                                if !matches!(response.resp_type(), ResponseType::None) {
                                                    stream.write_all(&response_bytes(response)).await.unwrap();
                                                } else {
                                                    continue;
                                                }
                                            }
                                        },
                                        Err(e) => {
                                            println!("from tokio inner: {e:?}");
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