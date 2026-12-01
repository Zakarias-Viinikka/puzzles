//https://neetcode.io/problems/string-encode-and-decode/question?list=neetcode150
use std::fmt::Write;

use crate::helpers::*;

fn main() {
    let test = vec![
        "hello".to_string(),
        " world".to_string(),
        " tomorrow".to_string(),
        " is".to_string(),
    ];
    let test2 = encode(test);
    println!("{test2}");
}

pub fn encode(strs: Vec<String>) -> String {
    let mut final_string = "".to_string();
    for item in strs.into_iter() {
        write!(final_string, "{}#{item}", item.len()).unwrap();
    }
    final_string
}

enum DecodeState {
    GetInstruction,
    GetString(usize),
}

struct GetInstruct {
    position_to_start: i64,
    length: usize,
}
pub fn decode(s: String) -> Vec<String> {
    let decoded_list: Vec<String> = vec![];
    let mut position: usize = 0;
    let mut ds = DecodeState::GetInstruction;
    loop {
        match ds {
            DecodeState::GetInstruction => match get_instruction(&mut ds, &mut position, &s) {
                Some(_) => continue,
                None => return decoded_list,
            },
            DecodeState::GetString(get_instruct) => do_instruct(),
        }
    }
}

mod helpers {
    use super::*;
    pub fn get_instruction(
        decode_state: &mut DecodeState,
        position: &mut usize,
        string_being_coded: &str,
    ) -> Option<DecodeState> {
        let mut new_length = "".to_string();
        for character in string_being_coded.chars().skip(*position) {
            if character != '#' {
                *position += 1;
                new_length.push(character);
            } else {
                break;
            }
        }
        let new_length: Option<usize> = new_length.parse().ok();
        match new_length {
            Some(nl) => Some(DecodeState::GetString(nl)),
            None => None,
        }
    }
}
