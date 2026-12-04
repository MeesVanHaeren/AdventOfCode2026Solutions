use std::fs::File;
use std::io::prelude::*;
use std::path::Path;

pub fn get_input(path : &str) -> String {
    let path = Path::new(path);
    let mut file = match File::open(&path) {
        Err(why) => panic!("Expected a file at {}, instead got: {}", &path.display(), why),
        Ok(file) => file,
    };

    let mut output = String::new();
    return match file.read_to_string(&mut output) {
        Err(why) => panic!("couldn't read {}: {}", &path.display(), why),
        Ok(_) => output.trim().to_string()
    };
}