// This one seems laughably easy? : 8-1

// Oh. : 8-2

pub fn solve(input : String) -> String {
    let mut split = input.split('\n');

    let seed = split.next().expect("Invalid input: Missing everything").split(' ').nth(1).expect("Missing seed");
    let start : usize = split.next().expect("Invalid input: Missing everything").split(' ').nth(2).expect("Missing seed").parse::<usize>().expect("Parse error in start")-1+100000000000000; // It seems it wasn't made with null indexing in mind, lol, got me good
    let length : usize = split.next().expect("Invalid input: Missing everything").split(' ').nth(2).expect("Missing seed").parse().expect("Parse error in length");

    let mut working_password : Vec<char> = seed.to_string().chars().collect();

    let mut N : usize = 0;
    while working_password.len() < start+length {
        let mut sequence : Vec<char> = working_password[N..N+N+1].iter().map(|x| *x).collect();
        sequence.reverse();
        working_password.append(&mut sequence);
        N += 1;
    }

    let password : String = working_password[start..start+length].iter().collect();

    format!("The pass password is: {}",password)
}