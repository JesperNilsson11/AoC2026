use std::{fs, path::Path};
use std::collections::HashMap;

fn part1(file: String) -> i64 {
    let input = fs::read_to_string(file).unwrap();

    let mut nums: Vec<_> = input.lines().map(|x| x.parse::<i64>().unwrap()).collect();
    let mut map: HashMap<i64, i64> = HashMap::new();
    for n in nums {
        *map.entry(n).or_insert(0) += 1;
    }
    let mut nums: Vec<(i64, i64)> = Vec::new();
    for e in map {
        nums.push(e);
    }
    nums.sort_by_key(|k| k.1);
    nums.reverse();
    nums[0].0 * nums[1].0 * nums[2].0
}

fn part2(file: String) -> i64 {
    let input = fs::read_to_string(file).unwrap();

    let mut nums: Vec<_> = input.lines().map(|x| x.parse::<i64>().unwrap()).collect();
    let mut map: HashMap<i64, i64> = HashMap::new();
    for n in nums {
        *map.entry(n).or_insert(0) += 1;
    }
    let mut nums: Vec<(i64, i64)> = Vec::new();
    for e in map {
        nums.push(e);
    }
    nums.sort_by_key(|k| k.1);
    nums[0].0 * nums[1].0 * nums[2].0
}

fn main() {
    let file = file!();
    let nr = Path::new(file).file_stem().unwrap().to_str().unwrap()[3..]
        .parse::<i32>()
        .unwrap_or(0);

    println!("Day {}!", nr);
    println!("{}", part1("input".to_string() + &nr.to_string() + ".txt"));
    println!("{}", part2("input".to_string() + &nr.to_string() + ".txt"));
}

#[test]
fn test_part1() {
    let file = file!();
    let nr = (&Path::new(file).file_stem().unwrap().to_str().unwrap()[3..])
        .parse::<i32>()
        .unwrap_or(0);
    assert_eq!(0, part1("test".to_string() + &nr.to_string() + ".txt"));
}

#[test]
fn test_part2() {
    let file = file!();
    let nr = (&Path::new(file).file_stem().unwrap().to_str().unwrap()[3..])
        .parse::<i32>()
        .unwrap_or(0);
    assert_eq!(0, part2("test".to_string() + &nr.to_string() + ".txt"));
}
