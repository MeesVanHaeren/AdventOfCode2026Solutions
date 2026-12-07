// This would require a recursive solution, methinks.
// Start from SHOVEL, and evaluate both points.
// if it's a location, return it's location. This is the termination point. 
// If it's a relative position, process it, and return it with it's relative distance.
// If it's a halfway position, process both locations, and take half the difference.

// As with 7-2: It clearly wants me to derive coordinates from a between instruction if it's mentioned in it's second half.
// So I should make some kind of fallback if it can't get a key out of the list
// Also, apparantly names aren't unique????? So refactor this into a different approach I must. 
// And since there's multiple things to evaluate anyway I need to refactor this to have a stack based approach also
// god motherfucking
// DAMN

use std::collections::HashMap;

// trait Instruction {
//     fn evaluate(&self) -> (usize, usize);
//     fn getName(&self) -> &str;
// }

// struct Absolute {
//     coordinates : (usize,usize),
//     name : String
// }
// impl Absolute {
//     fn new(coordinates : (usize,usize), name : String) -> Absolute {
//         Absolute {coordinates,name}
//     }
// }
// impl Instruction for Absolute {
//     fn evaluate(&self) -> (usize,usize) {
//         self.coordinates
//     }

//     fn getName(&self) -> &str {
//         &self.name
//     }
// }

// struct Relative<'a> {
//     from : Box<&'a dyn Instruction>,
//     steps : (usize,usize),
//     name : String
// }
// impl Relative<'_> {
//     fn new(steps : (usize,usize), name : String) -> Absolute {
//         Absolute {coordinates,name}
//     }
// }
// impl Instruction for Relative<'_> {
//     fn evaluate(&self) -> (usize,usize) {
//         self.coordinates
//     }

//     fn getName(&self) -> &str {
//         &self.name
//     }
// }

pub fn solve(input : String) -> String {
    let instructions = input.split('\n');

    let mut instruction_map : HashMap<String, Vec<String>> = HashMap::new();

    for instruction in instructions {
        let mut words = instruction.split(' ');
        //Location name
        let key = words.next().expect(&format!("Unexpected parse in row {}",instruction));
        //Is
        words.next();
        // at || from || between
        instruction_map.insert(key.to_string(),words.map(|x| x.to_string()).collect());
    }

    let shovel_instruction : Vec<String> = instruction_map.get("SHOVEL").expect("No shovel in collection").clone(); 

    let shovel_coordinates = evaluate(&instruction_map,shovel_instruction);

    format!("Shovel is at: {},{}",shovel_coordinates.0,shovel_coordinates.1)
}

fn evaluate (instructions : &HashMap<String, Vec<String>>, location : Vec<String>) -> (usize,usize){
    let mut iter = location.iter();
    let word = iter.next().expect("Cannot evaluate empty instruction").as_str();
    return match word {
        "at" => {
            let mut split = iter.next().expect("Invalid at instruction").split(',');
            (split.next().expect("Invalid at instruction").parse().expect("Invalid parse in at instrctuin"),split.next().expect("Invalid at instruction").parse().expect("Invalid parse in at instrctuin"))
        },
        "between" => {
            // iterate over between
            // iter.next().expect("invalid between statement");

            let from_string = iter.next().expect("invalid between statement");
            let from = {instructions.get(from_string).expect(&format!("Between instruction points to invalid first instruction: {} in {}",from_string, location.iter().map(|x| x.clone()).collect::<String>())).clone()};

            // iterate over and
            iter.next().expect("invalid between statement");

            let to = {instructions.get(iter.next().expect("invalid between statement")).expect("Between instruction points to invalid second instruction").clone()};

            let from_coords = evaluate(instructions, from);
            let to_coords = evaluate(instructions,to);

            ((from_coords.0 as isize + ((to_coords.0 as isize - from_coords.0 as isize)/2)) as usize,(from_coords.1 as isize + ((to_coords.1 as isize - from_coords.1 as isize)/2)) as usize)
        },
        _ => {
            let mut split = word.split(',');

            let mut coordinates : Vec<isize> = vec![];

            for item in split {
                if &item[0..1] == "-" {
                    coordinates.push(0-(&item[1..]).parse::<isize>().expect(&format!("Unexpected number parse in from, from number: {} in {}",item,location.iter().map(|x| x.clone()).collect::<String>())));
                } else {
                    coordinates.push((&item[1..]).parse::<isize>().expect(&format!("Unexpected number parse in from, from number: {} in {}",item,location.iter().map(|x| x.clone()).collect::<String>())));
                }
                }

            //Iter over the from
            iter.next().expect("Invalid from instruction");
            let from = iter.next().expect("Invalid from instruction");
            let instruction = {instructions.get(from).expect("From instruction points to invalid instruction").clone()};
            let result = evaluate(instructions,instruction);
            (((result.0 as isize) + coordinates[0]) as usize, ((result.1 as isize) + coordinates[1]) as usize)
        }
    }
}