use std::fs::File;
use std::io::Read;

pub fn run() {
    let mut f = File::open("src/day10.txt").unwrap();
    let mut s = String::new();
    f.read_to_string(&mut s).unwrap();
}

