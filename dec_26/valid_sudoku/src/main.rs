//https://neetcode.io/problems/valid-sudoku/question?list=neetcode150

use std::collections::HashMap;

use std::collections::hash_map::Entry;
/*
You are given a 9 x 9 Sudoku board board. A Sudoku board is valid if the following rules are followed:

Each row must contain the digits 1-9 without duplicates.
Each column must contain the digits 1-9 without duplicates.
Each of the nine 3 x 3 sub-boxes of the grid must contain the digits 1-9 without duplicates.
Return true if the Sudoku board is valid, otherwise return false
 */
fn main() {
    let board: Vec<Vec<char>> = vec![
        vec!['1', '2', '.', '.', '3', '.', '.', '.', '.'],
        vec!['4', '.', '.', '5', '.', '.', '.', '.', '.'],
        vec!['.', '9', '8', '.', '.', '.', '.', '.', '3'],
        vec!['5', '.', '.', '.', '6', '.', '.', '.', '4'],
        vec!['.', '.', '.', '8', '.', '3', '.', '.', '5'],
        vec!['7', '.', '.', '.', '2', '.', '.', '.', '6'],
        vec!['.', '.', '.', '.', '.', '.', '2', '.', '.'],
        vec!['.', '.', '.', '4', '1', '9', '.', '.', '8'],
        vec!['.', '.', '.', '.', '8', '.', '.', '7', '9'],
    ];

    let raw_box = get_box(&board, 0, 0);

    let test_list: Vec<Vec<char>> = raw_box
        .chunks(3)
        .map(|chunk| chunk.iter().copied().copied().collect())
        .collect();

    for row in test_list {
        //println!("{row:?}")
    }

    let final_result = is_valid_sudoku(board);
    //println!("is valid sudoku: {final_result:?}");
}

pub fn is_valid_sudoku(board: Vec<Vec<char>>) -> bool {
    for x in 0..3 {
        for y in 0..3 {
            let x = x * 3;
            let y = y * 3;
            if check_single_box(&board, x, y).is_some() {
                //println!("box duplicate");
                //println!("happened at [x, y] [{x}, {y}]");
                return false;
            }
        }
    }

    for x in 0..9 {
        let vertical_result = check_for_duplicate(get_vertical(&board, x));
        if vertical_result.is_some() {
            //println!("vertical duplicate");
            return false;
        }
    }
    for x in 0..9 {
        let get_horizontal_result = check_for_duplicate(get_horizontal(&board, x));
        if get_horizontal_result.is_some() {
            //println!("horizontal duplicate");
            return false;
        }
    }
    return true;
}

#[derive(Debug)]
pub struct FoundDuplicate {}

fn check_single_box(board: &Vec<Vec<char>>, x: usize, y: usize) -> Option<FoundDuplicate> {
    let boxical = get_box(board, x, y);
    check_for_duplicate(boxical)
}

fn check_for_duplicate(list_of_char: Vec<&char>) -> Option<FoundDuplicate> {
    let mut map: HashMap<usize, &char> = HashMap::new();
    for x in list_of_char {
        'block: {
            let Ok(num) = x.to_string().parse::<usize>() else {
                break 'block;
            };
            match map.entry(num) {
                Entry::Occupied(_) => {
                    //println!("duplicate num: {x}");
                    //println!("list being checked: {list_of_char:?}");
                    return Some(FoundDuplicate {});
                }
                Entry::Vacant(slot) => slot.insert(x),
            };
        }
    }
    None
}

fn get_vertical(board: &Vec<Vec<char>>, row_to_get: usize) -> Vec<&char> {
    let tmp = board[row_to_get].iter().map(|x| &*x).collect();
    tmp
}

fn get_horizontal(board: &Vec<Vec<char>>, row_to_get: usize) -> Vec<&char> {
    let mut cols: Vec<&char> = vec![];
    board.iter().for_each(|row| cols.push(&row[row_to_get]));
    cols
}

fn get_box(board: &Vec<Vec<char>>, x_start: usize, y_start: usize) -> Vec<&char> {
    let mut cols: Vec<&char> = vec![];
    let board = board.iter().skip(y_start).take(3);
    board.for_each(|y_rows| cols.extend(y_rows.iter().skip(x_start).take(3)));
    cols
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn box_has_duplicate() {
        let test = vec!['1', '.', '.', '.', '.', '.', '.', '.', '1'];
        let test2 = test.iter().map(|x| &*x).collect::<Vec<&char>>();
        let Some(result) = check_for_duplicate(test2) else {
            panic!("should have found duplicate")
        };
    }

    #[test]
    fn box_doesnt_has_duplicate() {
        let test = vec!['0', '.', '.', '.', '.', '.', '.', '.', '1'];
        let test2 = test.iter().map(|x| &*x).collect::<Vec<&char>>();
        if check_for_duplicate(test2).is_some() {
            panic!("shouldn't have found duplicate")
        };
    }
}
