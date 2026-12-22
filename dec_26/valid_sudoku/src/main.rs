//https://neetcode.io/problems/valid-sudoku/question?list=neetcode150

/*
You are given a 9 x 9 Sudoku board board. A Sudoku board is valid if the following rules are followed:

Each row must contain the digits 1-9 without duplicates.
Each column must contain the digits 1-9 without duplicates.
Each of the nine 3 x 3 sub-boxes of the grid must contain the digits 1-9 without duplicates.
Return true if the Sudoku board is valid, otherwise return false
 */
use helpers::*;
fn main() {
    let board: Vec<Vec<char>> = vec![
        vec!['1', '2', '.', '.', '3', '.', '.', '.', '.'],
        vec!['4', '.', '.', '5', '.', '.', '.', '.', '.'],
        vec!['.', '9', '1', '.', '.', '.', '.', '.', '3'],
        vec!['5', '.', '.', '.', '6', '.', '.', '.', '4'],
        vec!['.', '.', '.', '8', '.', '3', '.', '.', '5'],
        vec!['7', '.', '.', '.', '2', '.', '.', '.', '6'],
        vec!['.', '.', '.', '.', '.', '.', '2', '.', '.'],
        vec!['.', '.', '.', '4', '1', '9', '.', '.', '8'],
        vec!['.', '.', '.', '.', '8', '.', '.', '7', '9'],
    ];

    let raw_box = get_box(&board, 3, 3);

    let test_list: Vec<Vec<char>> = raw_box
        .chunks(3)
        .map(|chunk| chunk.iter().copied().copied().collect())
        .collect();

    for row in test_list {
        println!("{row:?}")
    }
}

pub fn is_valid_sudoku(board: Vec<Vec<char>>) -> bool {
    for x in 0..3 {
        for y in 0..3 {
            if !check_single_box(&board, x, y) {
                return false;
            }
        }
    }
    return true;
}

fn check_single_box(board: &Vec<Vec<char>>, x: usize, y: usize) -> bool {
    let vertical = get_vertical(board, x);
    let horizontal = get_horizontal(board, y);
    let boxical = get_box(board, x, y);
    todo!()
}

fn get_vertical(board: &Vec<Vec<char>>, row_to_get: usize) -> &Vec<char> {
    &board[row_to_get]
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

mod helpers {
    use super::*;
}
