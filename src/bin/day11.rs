use std::{fs, path::Path};
use std::collections::{HashMap, HashSet};

use Instruction::*;

fn part1(input: &str) -> i64 {
    let mut acc = 2026;

    for line in input.lines() {
        let words: Vec<_> = line.split_whitespace().collect();

        let mut run = true;
        if words.len() > 5 {
            assert_eq!(words[6], "acc");
            let test = words[8].parse().unwrap();
            match words[7] {
                "<" => {
                    if acc >= test {
                        run = false;
                    }
                }
                ">" => {
                    if acc <= test {
                        run = false;
                    }
                }
                _ => panic!("Bad operator"),
            }
        }

        if run {
            if words[2] == "acc" {
                let mut val: i64 = words[4].parse().unwrap();
                if words[3] == "+" {
                    acc += val;
                } else {
                    acc -= val;
                }
            } else {
                let val: i64 = words[2].parse().unwrap();
                if words[3] == "+" {
                    acc += val;
                } else {
                    acc = val - acc;
                }
            }
        }
    }
    

    acc
}

#[derive(Debug)]
enum Instruction {
    Add(i64, char, i64),
    AccMinusVal(i64, char, i64),
    ValMinusAcc(i64, char, i64),
}

fn part2(input: &str) -> i64 {
    let mut instructions = Vec::new();

    for line in input.lines() {
        let words: Vec<_> = line.split_whitespace().collect();
        let mut op = '*';
        let mut test = 0;

        if words.len() > 5 {
            assert_eq!(words[6], "acc");
            test = words[8].parse().unwrap();
            op = words[7].chars().next().unwrap();
        }
        if words[2] == "acc" {
            let mut val: i64 = words[4].parse().unwrap();
            if words[3] == "+" {
                instructions.push(Add(val, op, test));
            } else {
                instructions.push(AccMinusVal(val, op, test));
            }
        } else {
            let val: i64 = words[2].parse().unwrap();
            if words[3] == "+" {
                instructions.push(Add(val, op, test));
            } else {
                instructions.push(ValMinusAcc(val, op, test));
            }
        }
    }

    instructions.reverse();

    let mut range: HashSet<(i64, i64)> = HashSet::new();
    range.insert((2026,2026));

    for instruction in instructions {
        let mut new_range = HashSet::new();
        match instruction {
            Add(val, op, test) => {
                match op {
                    '<' => {
                        let t = test + val;
                        for mut r in range {
                            if r.1 < t {
                                new_range.insert((r.0 - val, r.1 - val));
                            } else if r.0 < t {
                                new_range.insert((r.0 - val, test - 1));
                            }
                            if r.0 >= test {
                                new_range.insert(r);
                            } else if r.1 >= test {
                                new_range.insert((test, r.1));
                            }
                        }
                    }
                    '>' => {
                        let t = test + val;
                        for mut r in range {
                            if r.0 > t {
                                new_range.insert((r.0 - val, r.1 - val));
                            } else if r.1 > t {
                                new_range.insert((test + 1, r.1 - val));
                            }
                            if r.1 <= test {
                                new_range.insert(r);
                            } else if r.0 <= test {
                                new_range.insert((r.0, test));
                            }
                        }
                    }
                    _ => {
                        for mut r in range {
                            new_range.insert((r.0 - val, r.1 - val));
                        }
                    }
                }
            }
            AccMinusVal(val, op, test) => {
                match op {
                    '<' => {
                        let t = test - val;
                        for mut r in range {
                            if r.1 < t {
                                new_range.insert((r.0 + val, r.1 + val));
                            } else if r.0 < t {
                                new_range.insert((r.0 + val, test - 1));
                            }
                            if r.0 >= test {
                                new_range.insert(r);
                            } else if r.1 >= test {
                                new_range.insert((test, r.1));
                            }
                        }
                    }
                    '>' => {
                        let t = test - val;
                        for mut r in range {
                            if r.0 > t {
                                new_range.insert((r.0 + val, r.1 + val));
                            } else if r.1 > t {
                                new_range.insert((test + 1, r.1 + val));
                            }
                            if r.1 <= test {
                                new_range.insert(r);
                            } else if r.0 <= test {
                                new_range.insert((r.0, test));
                            }
                        }
                    }
                    _ => {
                        for mut r in range {
                            new_range.insert((r.0 + val, r.1 + val));
                        }
                    }
                }
            }
            ValMinusAcc(val, op, test) => {
                match op {
                    '<' => {
                        let t = val - test;
                        for mut r in range {
                            if t < r.1 {
                                new_range.insert((val - r.1, val - r.0));
                            } else if t < r.0 {
                                new_range.insert((val - r.1, test - 1));
                            }
                            if r.0 >= test {
                                new_range.insert(r);
                            } else if r.1 >= test {
                                new_range.insert((test, r.1));
                            }
                        }
                    }
                    '>' => {
                        let t = val - test;
                        for mut r in range {
                            if t > r.0 {
                                new_range.insert((val - r.1, val - r.0));
                            } else if t > r.1 {
                                new_range.insert((val - r.1, test + 1));
                            }
                            if r.1 <= test {
                                new_range.insert(r);
                            } else if r.0 <= test {
                                new_range.insert((r.0, test));
                            }
                        }
                    }
                    _ => {
                        for mut r in range {
                            new_range.insert((val - r.1, val - r.0));
                        }
                    }
                }
            }
        }

        let mut v: Vec<(i64, i64)> = Vec::new();
        for r in new_range {
            v.push(r);
        }
        v.sort();
        let mut found = true;
        while found {
            found = false;
            for i in 0..v.len()-1 {
                if v[i].1 + 1 >= v[i+1].0 {
                    found = true;
                    let r1 = v.remove(i+1);
                    let r0 = v.remove(i);
                    v.push((r0.0, r1.1));
                    v.sort();
                    break;
                }
            }
        }
        let mut new_range = HashSet::new();
        for vv in v {
            new_range.insert(vv);
        }
        range = new_range;
    }

    let mut count = 0;

    for v in range {
        count += v.1 - v.0 + 1;
    }

    count
}

fn main() {
    let file = file!();
    let nr = Path::new(file).file_stem().unwrap().to_str().unwrap()[3..]
        .parse::<i32>()
        .unwrap_or(0);
    let input = fs::read_to_string("input".to_string() + &nr.to_string() + ".txt").unwrap();

    println!("Day {}!", nr);
    println!("{}", part1(&input));
    println!("{}", part2(&input));
}

#[test]
fn test_part1() {
    let file = file!();
    let nr = (&Path::new(file).file_stem().unwrap().to_str().unwrap()[3..])
        .parse::<i32>()
        .unwrap_or(0);
    let input = fs::read_to_string("test".to_string() + &nr.to_string() + ".txt").unwrap();
    assert_eq!(3545, part1(&input));
}

#[test]
fn test_part2() {
    let file = file!();
    let nr = (&Path::new(file).file_stem().unwrap().to_str().unwrap()[3..])
        .parse::<i32>()
        .unwrap_or(0);
    let input = fs::read_to_string("test".to_string() + &nr.to_string() + ".txt").unwrap();
    assert_eq!(40, part2(&input));
}
