use std::collections::HashMap;
use std::{fs, path::Path};

fn part1(input: &str) -> i64 {
    let mut count: i64 = 0;

    for line in input.lines() {
        let line = line.as_bytes();

        for i in 1..line.len() + 1 {
            let mut pat: Vec<_> = Vec::from(&line[0..i]);

            let mut found = true;
            let size = pat.len();
            for j in 0..line.len() {
                let index = j % size;
                if pat[index] == b'?' {
                    pat[index] = line[j];
                } else if line[j] != b'?' && pat[index] != line[j] {
                    found = false;
                    break;
                }
            }

            if found {
                count += size as i64;
                break;
            }
        }
    }

    count
}

fn part2(input: &str) -> i64 {
    let mut count: i64 = 0;

    let input: Vec<u8> = input.lines().fold(Vec::new(), |mut acc, l| {
        acc.extend_from_slice(l.as_bytes());
        acc
    });

    for i in 1..input.len() + 1 {
        let mut pat: Vec<_> = Vec::from(&input[0..i]);
        let mut found = true;
        let size = pat.len();
        for j in 0..input.len() {
            let index = j % size;
            if pat[index] == b'?' {
                pat[index] = input[j];
            } else if input[j] != b'?' && pat[index] != input[j] {
                found = false;
                break;
            }
        }
        if found {
            count += size as i64;
            break;
        }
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
    assert_eq!(0, part1(&input));
}

#[test]
fn test_part2() {
    let file = file!();
    let nr = (&Path::new(file).file_stem().unwrap().to_str().unwrap()[3..])
        .parse::<i32>()
        .unwrap_or(0);
    let input = fs::read_to_string("test".to_string() + &nr.to_string() + ".txt").unwrap();
    assert_eq!(0, part2(&input));
}
