use std::collections::HashSet;
use std::cmp::min;

pub fn solve(input : String) -> String{
    let mut grid : HashSet<(i32, i32)> = HashSet::new();
    let mut row = 0;
    let mut column = 0;
    let mut width : i32 = 0;
    for character in input.chars() {
        match character {
            '#' => {
                grid.insert((column,row));
                column += 1;
            },
            '.' => {
                column += 1;
            },
            '\n'=> {
                width = column-1;
                column = 0;
                row += 1;
            }
            _ => panic!("Unexpected character \"{}\" in parser", character)
        }
    }
    let height = row;

    // println!("Grid has a grid of {} {}",width,height);

    let mut squares = 0;

    for tree in &grid {
        let squares_to_check = min(width - tree.0, height - tree.1);

        for size in 1..squares_to_check+1 {
            // println!("Checking for square at ({},{}) with size {}",tree.0,tree.1,size);
            let transformation : (i32,i32) = (size,0);
            let current_tree = tree;
            let possible_tree : (i32,i32) = transform(&current_tree, &transformation);
            if grid.contains(&possible_tree) {
                let transformation : (i32,i32) = rotate(&transformation,90_f64);
                let current_tree = possible_tree;
                let possible_tree : (i32,i32) = transform(&current_tree, &transformation);
                if grid.contains(&possible_tree) {
                    let transformation : (i32,i32) = rotate(&transformation,90_f64);
                    let current_tree = possible_tree;
                    let possible_tree : (i32,i32) = transform(&current_tree, &transformation);                    if grid.contains(&possible_tree) {
                        squares += 1;
                    }
            }
            }
        }
    }

    // println!("{}{}\n{}{}",grid.contains(&(0,0)),grid.contains(&(width,0)),grid.contains(&(0,height)),grid.contains(&(width,height)));

    format!("Squares: {}", squares)
}

fn rotate (vector : &(i32,i32), degrees : f64) -> (i32,i32){
    let mut out : (f64,f64) = (f64::from(vector.0),f64::from(vector.1));
    let degrees = degrees.to_radians();
    out.0 = (vector.0 as f64 * degrees.cos()) - (vector.1 as f64 * degrees.sin());
    out.1 = (vector.0 as f64 * degrees.sin()) + (vector.1 as f64 * degrees.cos());
    (out.0 as i32, out.1 as i32)
}

fn transform (vector : &(i32,i32), addition : &(i32,i32)) -> (i32,i32) {
    (vector.0 + addition.0, vector.1 + addition.1)
}