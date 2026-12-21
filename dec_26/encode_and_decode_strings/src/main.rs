//https://neetcode.io/problems/string-encode-and-decode/question?list=neetcode150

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
    let test3 = decode(test2);
    println!("{test3:?}");
}

pub fn encode(strs: Vec<String>) -> String {
    let mut final_string = "".to_string();
    for item in strs.into_iter() {
        write!(final_string, "{}#{item}", item.len()).unwrap();
    }
    final_string
}

pub fn decode(s: String) -> Vec<String> {
    let mut s = s.chars();
    let mut items: Vec<String> = vec![];
    loop {
        let mut keep_going = true;
        let how_many_chars = get_how_many_chars(&mut s);
        match how_many_chars {
            Ok(nr_of_chars_to_add) => items.push(add_item(nr_of_chars_to_add, &mut s)),
            Err(e) => keep_going = false,
        }
        if !keep_going {
            break;
        };
    }
    items
}

mod helpers {
    use super::*;
    pub fn get_how_many_chars(s: &mut Chars<'_>) -> Result<u64, String> {
        let mut pre_parsed = "".to_string();
        loop {
            let next_char = s.next();
            if next_char.is_none() {
                return Err("all done".into());
            } else {
                if next_char.unwrap() == '#' {
                    return Ok(pre_parsed.parse::<_>().unwrap());
                }
            }
            pre_parsed.push_str(&next_char.unwrap().to_string());
        }
    }

    pub fn add_item(nr_of_chrs: u64, s: &mut Chars<'_>) -> String {
        s.take(nr_of_chrs as usize).collect()
    }
}
