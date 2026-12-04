use std::str::FromStr;
use std::fs::File;
use std::collections::{HashMap, BTreeMap};
use std::io::{Read};

fn bins_to_count_ns<K: Copy, V: Ord + Copy>(bins: &HashMap<K, V>) -> BTreeMap<V, Vec<K>> {
    let mut count_to_ns: BTreeMap<V, Vec<K>> = BTreeMap::new();
    for (count,n) in bins.iter().map(|(k, v)| (v, k)) {
        match count_to_ns.get_mut(&count) {
            Some(ns) => { ns.push(*n); }
            None => {
                let v = vec![*n];
                count_to_ns.insert(*count, v);
            }
        }
    }
    count_to_ns
}

pub fn run<'a>() {
    let mut f = File::open("src/day1.txt").unwrap();
    let mut s = String::new();
    f.read_to_string(&mut s).unwrap();
    let mut bins: HashMap<u32, u8> = HashMap::new();
    for l in s.lines().into_iter() {
        let n_res = u32::from_str(l);
        match n_res {
            Ok(n) => {
                match bins.get(&n) {
                    Some(count) => bins.insert(n, count+1),
                    None => bins.insert(n, 1)
                };
            },
            Err(_) => panic!("unable to parse.")
        }
    }

    // must common three
    let mut total = 0;
    let mut prod_first = 1;
    let mut prod_last = 1;
    let mut counts_ascending = bins_to_count_ns(&bins).into_iter().rev();
    while total < 3 {
        let (count, ns) = counts_ascending.next().unwrap();
        total += ns.len();
        print!("{}: {:?} ", count, ns);
        prod_first = ns.iter().fold(prod_first, |acc, el| acc * el);
    }
    total = 0;
    while total < 3 {
        let (count, ns) = counts_ascending.next_back().unwrap();
        total += ns.len();
        print!("{}: {:?} ", count, ns);
        prod_last = ns.iter().fold(prod_last, |acc, el| acc * el);
    }
    println!("\nfirst three product: {}\nlast three product: {}", prod_first, prod_last);
}
