use std::fs::File;
use std::io::Read;
use std::{thread, time};

const PRINT_SEARCH: bool = false;

pub fn run() {
    let mut f = File::open("src/day3.txt").unwrap();
    let mut s = String::new();
    f.read_to_string(&mut s).unwrap();
    let lines: Vec<Vec<u8>> = s
        .lines()
        .map(|l| l.chars().map(|c| c.try_into().unwrap()).collect())
        .collect();
    let n = lines.len();
    let m = lines.iter().peekable().peek().unwrap().len();

    let mut count_p1 = 0;
    for i0 in 0..(n - 1) {
        for j0 in 0..(m - 1) {
            let c00 = lines[i0][j0];
            if c00 != ('#' as u8) {
                continue;
            }
            for i1 in (i0 + 1)..n {
                for j1 in (j0 + 1)..m {
                    let c10 = lines[i1][j0];
                    let c01 = lines[i0][j1];
                    let c11 = lines[i1][j1];

                    if (c00 & c10 & c01 & c11) == ('#' as u8) && (i1 - i0) == (j1 - j0) {
                        count_p1 += 1;
                    }
                }
            }
        }
    }
    println!("part 1: {}", count_p1);

    let mut count_p2 = 0;
    for i0 in 0..(n - 1) {
        for j0 in 0..(m - 1) {
            let c00 = lines[i0][j0];
            if c00 != ('#' as u8) {
                continue;
            }
            for i1 in (i0 + 1)..n {
                // triangle going down from (i0,i1):
                //   0 1 2 3 4
                // 0
                // 1     *
                // 2   0 0 1
                // 3 0 0 1 0 1
                // 4 0 1 0 1 0 1
                // This denotes the opposite corner of the square
                // (i1,j1) denote the opposite corner of the square
                // this table represents where the a,b corners are given different opposite corners:
                // di | dj | dia | dja | dib | djb
                // ---|----|-----|-----|-----|----
                // -3 | -1 | -2  | 1   | -1  | -2
                // -4 | 2  | -1  | 3   | -3  | -1
                // -3 | 3  | 0   | 3   | -3  | 0
                // -4 | -2 | -3  | 1   | -1  | -3
                // Thus I propose that it will be some linear combination of di,dj, which i guess to
                // be:
                // dia = (di + dj)/2
                // dja = dj - dia
                // dib = -dja
                // djb = dia

                let di = (i1 - i0) as i32;
                for j1 in (0 as i32).max((j0 + 1) as i32 - (di - 1))..(n as i32).min((j0 + 1) as i32 + di) {
                    let (i0, j0) = (i0 as i32, j0 as i32);
                    let (i1, j1) = (i1 as i32, j1 as i32);
                    // everything within 1 norm with parity 2 will result in a nice square
                    let manhattan_distance = j1 - j0 + i1 - i0;
                    if manhattan_distance % 2 == 0 {
                        let dj = j1 - j0;
                        let dia = (di as i32 + dj) / 2;
                        let dja = dj - dia;
                        let dib = -dja;
                        let djb = dia;
                        let (ia, ja) = (i0 + dia, j0 + dja);
                        let (ib, jb) = (i0 + dib, j0 + djb);
                        if false
                            || ia < 0 || ia >= n as i32
                            || ja < 0 || ja >= m as i32
                            || ib < 0 || ib >= n as i32
                            || jb < 0 || jb >= m as i32 {
                            continue;
                        }

                        let c10 = lines[ia as usize][ja as usize];
                        let c01 = lines[ib as usize][jb as usize];
                        let c11 = lines[i1 as usize][j1 as usize];

                        if (c10 & c01 & c11) == ('#' as u8) {
                            count_p2 += 1;
                        }
                        if PRINT_SEARCH {
                            println!();
                            println!("{:?} {:?}", (i0, j0), (i1, j1));
                            println!();
                            for (i, l) in lines.iter().enumerate() {
                                for (j, c) in l.iter().enumerate() {
                                    let val = (i as i32, j as i32);
                                    if val == (i0, j0) {
                                        print!("\x1b[48;5;208m11\x1b[0m");
                                    } else if val == (ia, ja) {
                                        print!("\x1b[48;5;208m22\x1b[0m");
                                    } else if val == (ib, jb) {
                                        print!("\x1b[48;5;208m33\x1b[0m");
                                    } else if val == (i1, j1) {
                                        print!("\x1b[48;5;208m44\x1b[0m");
                                    } else {
                                        print!("{c}{c}", c=*c as char)
                                    }
                                }
                                print!("\n");
                            }
                            thread::sleep(time::Duration::from_millis(100));
                        }
                    }
                }
            }
        }
    }
    println!("part 2: {}", count_p2);
}
