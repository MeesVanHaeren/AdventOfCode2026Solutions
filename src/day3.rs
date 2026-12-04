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
            if grid.contains(&(tree.0 + size, tree.1)) && grid.contains(&(tree.0, tree.1 + size)) && grid.contains(&(tree.0+size,tree.1+size)) {
                squares += 1;
                // println!("Found one!");
            }
        }
    }

    // println!("{}{}\n{}{}",grid.contains(&(0,0)),grid.contains(&(width,0)),grid.contains(&(0,height)),grid.contains(&(width,height)));



    format!("This grid has {} squares of trees", squares)
}