#![allow(unused)]

use std::ops::{Div, Mul};

use crate::{codec::{decode::{ASTERISK, COLON, CR, CRLF, DOLLAR, HYPHEN, LF, PLUS, RespValue, SPACE}, resp_types::RespArray}, commands::response_builder::{NULL, Response, ResponseType::{self, Null}}};

pub fn response_bytes(response: Response) -> Vec<u8> {
    if matches!(response.resp_type(), Null) {
        return encode_blk(NULL, 0);
    }
    response_dispatcher(response.data())
}

fn response_dispatcher(value: &RespValue) -> Vec<u8> {
    match value {
        RespValue::Array(resp_array) => {encode_array(resp_array)},
        RespValue::BlkStr(bulk_string) => {encode_blk(bulk_string.data(), bulk_string.len())},
        RespValue::SmplStr(simple_string) => {encode_smpl(simple_string.data())},
        RespValue::Error(resp_error) => {encode_err(resp_error.data().0, resp_error.data().1)},
        RespValue::Int(int) => {encode_int(int)},
    }
}

fn encode_array(input_array: &RespArray) -> Vec<u8> {
    //sequence : *<length_n>CRLF<element_1...element_n>
    let mut resp_array: Vec<u8> = vec![ASTERISK];
    add_digits(input_array.len(), &mut resp_array);
    resp_array.extend([CRLF].into_iter().flatten());
    for resp_value in input_array.iter() {
        resp_array.extend(response_dispatcher(resp_value));
    }
    resp_array
}

fn encode_blk(data: &[u8], length: usize) -> Vec<u8> {
    //sequence : $<length>CRLF<data>CRLF
    //special case : "NULL" + length = 0 means Null Bulkstring
    //add header
    let mut blk_str = vec![DOLLAR];
    if data == NULL && length == 0 {
        blk_str.extend([b"-1", &CRLF].into_iter().flatten());
        return blk_str;
    }
    //add digits, using per digit to account for u8 width limits
    add_digits(length, &mut blk_str);
    //extend string with data and boundaries
    blk_str.extend([&CRLF, data, &CRLF].into_iter().flatten());
    blk_str
}

fn encode_smpl(data: &[u8]) -> Vec<u8> {
    //sequence : +<data>\r\n
    let mut smpl_str: Vec<u8> = Vec::new();
    smpl_str.extend([&[PLUS], data, &CRLF].into_iter().flatten());
    smpl_str
}

fn encode_err(code: &[u8], msg: &[u8]) -> Vec<u8> {
    //sequence : -<code> <msg>CRLF  /space between <Err> and <msg> matters
    let mut err: Vec<u8> = vec![HYPHEN];
    err.extend([code, &[SPACE], msg, &CRLF].into_iter().flatten());
    err
}

fn encode_int(int: &i64) -> Vec<u8> {
    //sequence : :<+/-><val>CRLF
    let mut int_str: Vec<u8> = vec![COLON];
    if *int < 0 {int_str.push(HYPHEN);}
    add_digits(int.abs() as usize, &mut int_str);
    int_str.extend([CRLF].into_iter().flatten());
    int_str
}

fn add_digits(num: usize, to_add: &mut Vec<u8>) {
    digits(num).iter()
        .map(|&digit| {
            to_add.push(b'0' + (digit as u8));
        }).for_each(drop);
}

fn digits(mut num: usize) -> Vec<usize> {
    if num == 0 { return vec![0] }
    let width = num_width(num);
    let mut digits = vec![0; width];
    let mut divisor = 1;
    for digit in digits.iter_mut().rev() {
        *digit = (num/divisor)%10;
        divisor *= 10;
    }
    digits
}

fn num_width(mut num: usize) -> usize {
    let mut width = 0;
    while num != 0 { num/=10; width+=1; }
    width
}

#[cfg(test)]
mod tests {
    use crate::codec::resp_types::{BulkString, RespError, RespErrorCode, SimpleString};

use super::*;

    #[test]
    fn test_header_vec() {
        let vec = vec![b'$', b'0' + 5];
        assert_eq!(vec[1], 53);
    }

    #[test]
    fn test_overflow() {
        let big_num: usize = 255;
        println!("{}", big_num as u8);
    }

    #[test]
    fn test_num_width() {
        let width = num_width(123400);
        println!("{width}");
        assert_eq!(width, 6);
    }

    #[test]
    fn test_digits() {
        let num = digits(2910235);
        println!("{num:?}");
        assert_eq!(num, [2,9,1,0,2,3,5]);
    }

    #[test]
    fn test_allocating_digits() {
        let mut result = vec![b'$'];
        digits(7).iter()
            .map(|&digit| {
                result.push(b'0' + (digit as u8));
            }).for_each(drop);
        println!("{result:?}");
        assert_eq!(result, b"$7");
    }

    #[test]
    fn test_blk_encode() {
        let output = encode_blk(&[104, 101, 108, 108, 111], 5);
        println!("{output:?}");
        assert_eq!(output, b"$5\r\nhello\r\n");
    }

    #[test]
    fn test_smpl_encode() {
        let output = encode_smpl(&[104, 101, 108, 108, 111]);
        println!("{output:?}");
        assert_eq!(output, b"+hello\r\n");
    }

    #[test]
    fn test_err_encode() {
        let r_err = RespError::new(RespErrorCode::ERR, b"unknown command");
        let wgtype_err = RespError::new(RespErrorCode::WRONGTYPE, b"wrong data type");
        let (code, msg) = r_err.data();
        let output = encode_err(code, msg);
        let (code, msg) = wgtype_err.data();
        let wgtype_output = encode_err(code, msg);
        println!("{output:?}");
        println!("{wgtype_output:?}");
        assert_eq!(output, b"-ERR unknown command\r\n");
        assert_eq!(wgtype_output, b"-WRONGTYPE wrong data type\r\n");
    }

    #[test]
    fn test_int_encode() {
        let output = encode_int(&1284);
        let neg_output = encode_int(&-23058);
        println!("{output:?}");
        println!("{neg_output:?}");
        assert_eq!(output, b":1284\r\n");
        assert_eq!(neg_output, b":-23058\r\n");
    }

    #[test]
    fn test_array_encode() {
        let input_array = RespArray::new(
            &[
                RespValue::SmplStr(SimpleString::new(b"howdy")),
                RespValue::Array(RespArray::new(
                    &[
                        RespValue::BlkStr(BulkString::new(b"howdy_bulk\0")),
                        RespValue::Int(12630),
                    ]
                ))
            ]
        );
        let output = encode_array(&input_array);
        println!("{output:?}");
        assert_eq!(output, b"*2\r\n+howdy\r\n*2\r\n$11\r\nhowdy_bulk\0\r\n:12630\r\n");
    }

    #[test]
    fn test_mainlogic() {
        let fake_response = Response::new(
            RespValue::Array(
                RespArray::new(
                    &[
                        RespValue::BlkStr(BulkString::new(b"testing")),
                    ]
                )
            )
        );
        let possible_response = Response::new(
            RespValue::Error(
                RespError::new(
                    RespErrorCode::ERR,
                    b"unknown command"
                )
            )
        );
        let fake_output = response_bytes(fake_response);
        let possible_output = response_bytes(possible_response);
        println!("{fake_output:?}");
        println!("{possible_output:?}");
        assert_eq!(fake_output, b"*1\r\n$7\r\ntesting\r\n");
        assert_eq!(possible_output, b"-ERR unknown command\r\n");
    }
}