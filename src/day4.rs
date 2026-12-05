use std::collections::HashSet;

// This one will be quite easy to bruteforce if you simply limit your possibility space. A lot of these
// barcodes aren't that wrong, and most of them don't even have all 7 goblins.

// In reality, like with the other puzzle that involved goblins, what we're really doing here is working with numbers
// We're counting in numbers that differ in base. A barcode with only O and G is base 2, and a barcode that has RGB is base 3.
// From there we count up until one of the numbers fits, since thee lower number will always be better, and
// counting ensures that we'll always try all combinations. 

// In order to start I'll need a function that gives me the goblins in a given row, and a function that tests the validity of a given pattern. 

pub fn solve(input : String) -> String{
        format!("Operations needed to print barcodes: {} \n Operations needed to print barcode: {}", solve_barcodes(&input), solve_barcode(&input))
    }

fn solve_barcodes(input : &String) -> usize {
    let mut input : Vec<Vec<char>> = input.split("\n").map(|x| x.chars().collect()).collect();

    let mut operations = 0;

    for row in input {
        operations += bruteforce_barcode(&row)
    }
    operations
}

fn solve_barcode(input : &String) -> usize {
    // bruteforce_barcode(&input.chars().filter(|x| *x != '\n').collect())
    0
}

fn bruteforce_barcode(input : &Vec<char>) -> usize {
    let goblins = get_goblins(input);
        
        if goblins.is_empty() {
            // if anything fits, just r would do it, but like, I'm not gonna check
            return 1
        }

        let mut cycles = vec![goblins.iter().cycle().peekable()];

        loop {
            let attempt : Vec<char> = cycles.iter_mut().map(|x| **x.peek().unwrap()).collect();
            
            println!("Trying: {}",attempt.iter().collect::<String>());

            if pattern_fits(&attempt, input) {
                return attempt.len() as usize;
            }
            
            let mut rollOver = true;
            for counter in cycles.iter_mut() {
                if rollOver {
                let goblin = counter.next();

                if goblin != goblins.last() {
                    rollOver = false;
                }
            }
        }

            if rollOver == true {
                cycles.push(goblins.iter().cycle().peekable());
            }

            }
}

fn get_goblins(input : &Vec<char>) -> Vec<char> {
    let mut set = HashSet::<char>::new();
    input.into_iter().for_each(|x| {set.insert(*x);});
    set.into_iter().filter(|x| *x != '?').collect()
}

fn pattern_fits(pattern: &Vec<char>, sequence: &Vec<char>) -> bool {

    for pair in sequence.iter().zip(pattern.iter().cycle()) {
        if *pair.0 == '?' {
            continue;
        }
        if *pair.0 != *pair.1 {
            return false
        }
    }

    true
}

