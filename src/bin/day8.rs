use std::{fs, path::Path};
use std::collections::HashMap;

fn part1(input: &str) -> String {
    let mut iter = input.lines();
    let seed = &iter.next().unwrap()["Seed: ".len()..];
    let start: usize = iter.next().unwrap()["Password start: ".len()..].parse().unwrap();
    let len: usize = iter.next().unwrap()["Password length: ".len()..].parse().unwrap();

    let mut string: Vec<u8> = seed.bytes().collect();
    let mut i = 0;
    while string.len() < start + len {
        for j in (i..i+i+1).rev() {
            string.push(string[j]);
        }

        i += 1;
    }

    String::from_utf8((&string[start-1..start+len-1]).to_vec()).unwrap()
}

fn part2(input: &str) -> String {
    let mut iter = input.lines();
    let seed = &iter.next().unwrap()["Seed: ".len()..];
    let mut start: usize = iter.next().unwrap()["Password start: ".len()..].parse().unwrap();
    let len: usize = iter.next().unwrap()["Password length: ".len()..].parse().unwrap();

    start += 100000000000000;
    let mut curr_len = seed.len();
    let mut i = 1;
    while curr_len + i < start + len {
        curr_len += i;
        i += 1;
    }

    let mut wanted_start = i;

    let mut string: Vec<u8> = seed.bytes().collect();
    let mut i = 1;
    while string.len() < wanted_start * 2 {
        for j in (i-1..i-1+i).rev() {
            string.push(string[j]);
        }
        i += 1;
    }

    let mut new_string = Vec::new();
    for j in (wanted_start-1..wanted_start*2-1).rev() {
        new_string.push(string[j]);
    }

    let ans = &new_string[start-curr_len-1..start-curr_len-1+len];
    let ans = str::from_utf8(ans).unwrap();

    ans.into()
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
    assert_eq!("dceacbed", part1(&input));
}

#[test]
fn test_part2() {
    let file = file!();
    let nr = (&Path::new(file).file_stem().unwrap().to_str().unwrap()[3..])
        .parse::<i32>()
        .unwrap_or(0);
    let input = fs::read_to_string("test".to_string() + &nr.to_string() + ".txt").unwrap();
    assert_eq!("edebcaac", part2(&input));
}
