// For day 5: I can keep a list of numbers that I know I can reach (hash set?), and numbers I have yet to process (queue?). 
// The algo starts at 0, then applies all operations to that. all of those products get added to the known and to process list.

// A product that comes out of an operation gets compared to the known list, and if it's not on there it gets added, and also added to the to process list. 

// If the to process queue is empty the algorithm is finished, and the known reachable numbers list gets summed up.


use std::collections::HashSet;
use std::collections::VecDeque;

trait Operation {
    fn evaluate (&self, input : i32) -> i32;
    fn get_name(&self) -> String;
}

struct Append {
    number : i32
}
impl Append {
    fn new (number : i32) -> Append {
        Append {number}
    }
}
impl Operation for Append {
    fn evaluate (&self, input: i32) -> i32 {
        let mut input : String = input.to_string();
        input.push_str(&self.number.to_string());
        input.parse().expect("Unexpected parse in append")
    }
    fn get_name(&self) -> String {
        format!("Append {}",self.number)
    }
}

struct Multiply {
    number : i32
}
impl Multiply {
    fn new (number : i32) -> Multiply {
        Multiply {number}
    }
}
impl Operation for Multiply {
    fn evaluate (&self, input: i32) -> i32 {
        input * self.number
    }
    fn get_name(&self) -> String {
        format!("Multiply {}",self.number)
    }
}

struct Divide {
    number : i32
}
impl Divide {
    fn new (number : i32) -> Divide {
        Divide {number}
    }
}
impl Operation for Divide {
    fn evaluate (&self, input: i32) -> i32 {
        input / self.number
    }
    fn get_name(&self) -> String {
        format!("Divide {}",self.number)
    }
}

struct Replace {
    target : i32,
    number : i32
}
impl Replace {
    fn new (target : i32, number : i32) -> Replace {
        Replace {target, number}
    }
}
impl Operation for Replace {
    fn evaluate (&self, input: i32) -> i32 {
        let mut out = String::new();
        for character in input.to_string().chars() {
            if character == self.target.to_string().chars().next().unwrap() {
                out.push(self.number.to_string().chars().next().unwrap());
            } else {
                out.push(character);
            }
        }
        out.parse().unwrap()
    }
    fn get_name(&self) -> String {
        format!("Replace {} with {}",self.target, self.number)
    }
}

struct Octal {
}
impl Octal {
    fn new () -> Octal {
        Octal{}
    }
}
impl Operation for Octal {
    fn evaluate (&self, input: i32) -> i32 {
        format!("{input:o}").parse().expect("Octal failed to parse for {input}")
    }
    fn get_name(&self) -> String {
        "Octalise".to_string()
    }
}
struct Backspace {
}
impl Backspace {
    fn new () -> Backspace {
        Backspace{}
    }
}
impl Operation for Backspace {
    fn evaluate (&self, input: i32) -> i32 {
        input/10
    }
    fn get_name(&self) -> String {
        "Backspace".to_string()
    }
}

pub fn solve(input : String) -> String {
    format!("Sum of reachable numbers with 3: {} Sum of reachable numbers: {}",solve_3_bruteforce(&input), solve_smart(&input))
}

fn solve_smart(input : &String) -> String {
    let operations = get_operations(input);

    let mut queue : VecDeque<i32> = VecDeque::new();
    queue.push_back(0);
    let mut known_digits : HashSet<i32> = HashSet::new();
    known_digits.insert(0);

    loop{
        if queue.len() <= 0 {
            break;
        }

        let current_digit = queue.pop_front().unwrap();

        for operation in &operations {
            let result = operation.evaluate(current_digit);

            if result < 10000 {
            // Insert returns true if the value was previously unknown and false if it already knew the value
            if known_digits.insert(result) {
                queue.push_back(result);
            }
        }
        }
    }

    let sum = known_digits.iter().map(|x| *x).reduce(|a, b| a+b).expect("unexpectedly, no numbers were reachable");
    sum.to_string()
}


fn solve_3_bruteforce(input : &String) -> String {
    let operations = get_operations(input);

    let mut reachable_numbers : HashSet<i32> = HashSet::new();

    reachable_numbers.insert(0); 

    let mut cycles = vec![operations.iter().cycle().peekable()];

        loop {
            let attempt : Vec<&Box<dyn Operation>> = cycles.iter_mut().map(|x| *x.peek().unwrap()).collect();
            
            if attempt.len() > 3 {
                break;
            }
            
            let mut display = 0;

            for operator in attempt {
                display = operator.evaluate(display);
            }

            reachable_numbers.insert(display);

            let mut roll_over = true;
            for cycle in cycles.iter_mut() {
                if roll_over {
                    let operation = cycle.next().unwrap();
                    if operation.get_name() != operations.last().unwrap().get_name() {
                        roll_over = false;
                    }
                }
        }

            if roll_over == true {
                cycles.push(operations.iter().cycle().peekable());
            }

        }

    let sum : i32 = reachable_numbers.iter().map(|x| *x).reduce(|a, b| a+b).expect("unexpectedly, no numbers were reachable");

    sum.to_string()
}

fn get_operations (input : &String) -> Vec<Box<dyn Operation>> {
    let mut operations : Vec<Box<dyn Operation>> = vec![];

    for button in input.split(" ") {
        // I forgot how to parse the clean way, so this is it.

        let mut button_chars = button.chars();
        let first = button_chars.nth(1).expect(&format!("Unexpected button {button}"));
        match first {
            'b' => operations.push(Box::new(Backspace::new())),
            'o' => operations.push(Box::new(Octal::new())),
            '*' => operations.push(Box::new(Multiply::new(button_chars.next().expect(&format!("Unexpected button {button}")).to_string().parse().expect(&format!("Unexpected button {button}"))))),
            '/' => operations.push(Box::new(Divide::new(button_chars.next().expect(&format!("Unexpected button {button}")).to_string().parse().expect(&format!("Unexpected button {button}"))))),
            _ => {
                // The only valid options left are append and replace, who both start with a number
                let first_number : i32 = first.to_string().parse().expect(&format!("Unexpected button {button}"));
                // next() to either ] or -
                button_chars.next();
                // next() to either nothing or >
                match button_chars.next() {
                    Some(_) => operations.push(Box::new(Replace::new(first_number,button_chars.next().expect(&format!("Unexpected button {button}")).to_string().parse().expect(&format!("Unexpected button {button}"))))),
                    None => operations.push(Box::new(Append::new(first_number)))
                }
            }
        }
    }
    operations
}