use std::{fs, path::Path};
use std::collections::HashMap;

fn part1(file: String) -> i64 {
    let input = fs::read_to_string(file).unwrap();

    let map: HashMap<char, i64> = [('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)].into();
    let mut pos = 0;

    for c in input.chars() {
        if !map.contains_key(&c) {
            break;
        }

        pos += 1;
        while pos % 6 != *map.get(&c).unwrap() {
            pos += 1;
        }
    }
    
    pos
}

fn part2(file: String) -> i64 {
    let input = fs::read_to_string(file).unwrap();

    let map: HashMap<char, i64> = [('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)].into();
    let mut pos = 0;
    let mut num_map: HashMap<i64, i64> = HashMap::new();

    for c in input.chars() {
        if !map.contains_key(&c) {
            break;
        }
        let num = map.get(&c).unwrap();
        *num_map.entry(*num).or_insert(0) += 1;
    }

    let mut found = true;
    while found {
        found = false;
        for i in 0..6 {
            let new_pos = (pos + 6 - i) % 6;
            let e = num_map.get_mut(&new_pos);

            if let Some(v) = e && *v > 0 {
                *v -= 1;
                found = true;
                pos += 6 - i;
                break;
            }
        }
    }
    
    pos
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
