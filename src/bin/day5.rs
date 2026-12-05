use std::vec;
use std::{fs, path::Path};
use std::collections::{HashMap, HashSet};

use crate::Actions::*;
#[derive(Debug)]
enum Actions {
    BKSP,
    OCT,
    NUM(i64),
    MUL(i64),
    DIV(i64),
    REPLACE((u8, u8)),
}

fn do_action(mut num: i64, action: &Actions) -> i64 {
    match action {
        BKSP => num / 10,
        OCT => {
            let mut new_num = 0;
            let mut mul = 1;

            while num > 0 {
                new_num += (num % 8) * mul;
                mul *= 10;
                num /= 8;
            }

            new_num
        }
        NUM(n) => num * 10 + n,
        MUL(n) => num * n,
        DIV(n) => num / n,
        REPLACE((s, d)) => {
            let mut str = num.to_string();
            unsafe {
                for b in str.as_bytes_mut() {
                    if b == s {
                        *b = *d;
                    }
                }
            }

            str.parse().unwrap()
        }
    }
}

fn part1(input: &str) -> i64 {
    let mut actions = Vec::new();

    let _ = input.split_ascii_whitespace().map(|s| {
        let s = &s[1..s.len()-1];

        if s == "bksp" {
            actions.push(BKSP);
        } else if s == "oct" {
            actions.push(OCT);
        } else if &s[0..1] == "*" {
            actions.push(MUL((&s[1..]).parse().unwrap()));
        } else if &s[0..1] == "/" {
            actions.push(DIV((&s[1..]).parse().unwrap()));
        } else if s.len() > 3 && &s[1..3] == "->" {
            actions.push(REPLACE((s.as_bytes()[0], s.as_bytes()[3])));
        } else {
            actions.push(NUM(s.parse().unwrap()));
        }
    }).count();

    let mut set = HashSet::new();
    let mut sum = 0;

    for a1 in &actions {
        for a2 in &actions {
            for a3 in &actions {
                let mut num = 0;
                num = do_action(num, a1);
                num = do_action(num, a2);
                num = do_action(num, a3);

                set.insert(num);
            }
        }
    }

    for n in set {
        sum += n;
    }

    sum
}

fn part2(input: &str) -> i64 {
    let mut actions = Vec::new();

    let _ = input.split_ascii_whitespace().map(|s| {
        let s = &s[1..s.len()-1];

        if s == "bksp" {
            actions.push(BKSP);
        } else if s == "oct" {
            actions.push(OCT);
        } else if &s[0..1] == "*" {
            actions.push(MUL((&s[1..]).parse().unwrap()));
        } else if &s[0..1] == "/" {
            actions.push(DIV((&s[1..]).parse().unwrap()));
        } else if s.len() > 3 && &s[1..3] == "->" {
            actions.push(REPLACE((s.as_bytes()[0], s.as_bytes()[3])));
        } else {
            actions.push(NUM(s.parse().unwrap()));
        }
    }).count();

    let mut set = HashSet::new();
    let mut sum = 0;
    let mut queue = vec![0];

    while let Some(q) = queue.pop() {
        for a in &actions {
            let mut num = do_action(q, a);

            if num > 9999 {
                num = q;
            }

            if set.insert(num) {
                queue.push(num);
            }
        }
    }

    for n in set {
        sum += n;
    }

    sum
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

// Too low 39658274

#[test]
fn test_part1() {
    let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    assert_eq!(4268, part1(input));
}

#[test]
fn test_part2() {
    let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    assert_eq!(35332647, part2(&input));
}

#[test]
fn test() {
    assert_eq!(3, do_action(0, &NUM(3)));
    assert_eq!(33, do_action(3, &NUM(3)));

    assert_eq!(0, do_action(0, &MUL(11)));
    assert_eq!(1353, do_action(123, &MUL(11)));

    assert_eq!(16, do_action(118, &DIV(7)));
    assert_eq!(2, do_action(16, &DIV(7)));
    assert_eq!(0, do_action(2, &DIV(7)));
    assert_eq!(0, do_action(0, &DIV(7)));

    assert_eq!(808, do_action(101, &REPLACE((b'1', b'8'))));
    assert_eq!(8, do_action(0, &REPLACE((b'0', b'8'))));

    assert_eq!(173, do_action(123, &OCT));
    assert_eq!(255, do_action(173, &OCT));

    assert_eq!(2, do_action(26, &BKSP));
    assert_eq!(0, do_action(2, &BKSP));
    assert_eq!(0, do_action(0, &BKSP));
}
