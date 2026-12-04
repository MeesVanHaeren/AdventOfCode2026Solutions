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

    let mut squares_straight = 0;

    for tree in &grid {
        let squares_to_check = min(width - tree.0, height - tree.1);

        for size in 1..squares_to_check+1 {
            // println!("Checking for square at ({},{}) with size {}",tree.0,tree.1,size);
            let current_tree = tree;
            let transformation : (i32,i32) = (size,0);
            let possible_tree : (i32,i32) = transform(&current_tree, &transformation);
            if grid.contains(&possible_tree) {
                let current_tree = possible_tree;
                let transformation : (i32,i32) = rotate(&transformation,90_f64);
                let possible_tree : (i32,i32) = transform(&current_tree, &transformation);
                if grid.contains(&possible_tree) {
                    let current_tree = possible_tree;
                    let transformation : (i32,i32) = rotate(&transformation,90_f64);
                    let possible_tree : (i32,i32) = transform(&current_tree, &transformation); 
                    if grid.contains(&possible_tree) {
                        squares_straight += 1;
                    }
            }
            }
        }
    }

    let mut squares_rotate = 0;
    // I can only think of a dirty solution here. I barely understand how it works but through trial and error it works and without duplicates.
    // Blazingly fast, still

    for first_tree in &grid {
        for second_tree in &grid {
            if first_tree == second_tree {
                continue;
            }
            let transformation = rotate(&difference(first_tree, second_tree),90_f64);
            let third_tree = transform(second_tree, &transformation);
            if 0_f64 >= angle(&transformation) && angle(&transformation) < 90_f64 && difference(first_tree, second_tree).0 >= 0 && difference(first_tree, second_tree).1 > 0 {
                // println!("Trying: {}, {}, {}",pt(first_tree),pt(second_tree),pt(&third_tree));
                if grid.contains(&third_tree) {
                let transformation = rotate(&difference(second_tree, &third_tree),90_f64);
                let fourth_tree = transform(&third_tree, &transformation);
                // println!("possible square? : {}, {}, {}, {}",pt(first_tree),pt(second_tree),pt(&third_tree),pt(&fourth_tree));
                if grid.contains(&fourth_tree) {
                    squares_rotate += 1;
                    // println!("found square: {}, {}, {}, {}",pt(first_tree),pt(second_tree),pt(&third_tree),pt(&fourth_tree));
                }
            }
            }
        }
    }

    // println!("{}{}\n{}{}",grid.contains(&(0,0)),grid.contains(&(width,0)),grid.contains(&(0,height)),grid.contains(&(width,height)));

    format!("Squares: {}, accounted for rotation: {}", squares_straight, squares_rotate)
}

fn rotate (vector : &(i32,i32), degrees : f64) -> (i32,i32){
    let mut out : (f64,f64) = (f64::from(vector.0),f64::from(vector.1));
    let degrees = degrees.to_radians();
    out.0 = (vector.0 as f64 * degrees.cos()) - (vector.1 as f64 * degrees.sin());
    out.1 = (vector.0 as f64 * degrees.sin()) + (vector.1 as f64 * degrees.cos());
    (out.0.round() as i32, out.1.round() as i32)
}

fn transform (vector : &(i32,i32), addition : &(i32,i32)) -> (i32,i32) {
    (vector.0 + addition.0, vector.1 + addition.1)
}

fn difference (source : &(i32,i32), destination : &(i32,i32)) -> (i32,i32) {
        (source.0 - destination.0, source.1 - destination.1)

}

// fn print_tuple (tuple : &(i32,i32)) -> String {
//     format!("({},{})",tuple.0,tuple.1)
// } 

fn angle (tuple : &(i32,i32)) -> f64 {
    (f64::from(tuple.0)/f64::from(tuple.1)).atan()
}