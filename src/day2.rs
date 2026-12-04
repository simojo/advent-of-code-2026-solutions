use std::fs::File;
use std::io::{Read};
use std::cmp::Ordering;

fn char_to_n(c: char) -> u32 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("uh oh")
    }
}

fn calc_dist(chars: &Vec<char>) -> u32 {
    let mut c_current: u32 = 0;
    let base = 6;
    let mut dist = 0;

    for cref in chars {
        let c = *cref;
        let ci = char_to_n(c);
        if ci == c_current {
            dist += base;
        } else if ci >= c_current {
            dist += ci - c_current;
        } else {
            dist += base - (c_current - ci)
        }
        c_current = ci;
    }
    return dist;
}

pub fn run() {
    let mut f = File::open("src/day2.txt").unwrap();
    let mut s = String::new();
    f.read_to_string(&mut s).unwrap();
    let mut chars: Vec<char> = s.chars().filter(|c| ['r', 'o', 'y', 'g', 'b', 'v'].contains(c)).collect();

    println!("part 1: {}", calc_dist(&chars));

    chars.sort_by(|a,b| {
        if *a == 'r' {
            return Ordering::Less;
        } else {
            let (ai, bi) = (char_to_n(*a), char_to_n(*b));
            if bi > ai {
                return Ordering::Greater;
            } else if bi < ai {
                return Ordering::Less;
            } else {
                return Ordering::Equal;
            }
        }
    });

    println!("part 2: {}", calc_dist(&chars));
}
