use std::{fs, path::Path};
use std::collections::HashMap;

fn part1(input: &str) -> i64 {
    let map: Vec<Vec<_>> = input.lines().map(|l| l.chars().collect()).collect();
    let width = map[0].len();
    let height = map.len();

    let mut count = 0;
    for y in 0..height-1 {
        for x in 0..width-1 {
            let dx = width - 1 - x;
            let dy = height - 1 - y;
            let min = if dx < dy { dx } else { dy };
            for size in 1..=min {
                if map[y][x] == '#' && map[y+size][x] == '#' && map[y][x+size] == '#' && map[y+size][x+size] == '#' {
                    count += 1;
                }
            }
        }
    }

    count
}

fn part2(input: &str) -> i64 {
    let map: Vec<Vec<_>> = input.lines().map(|l| l.chars().collect()).collect();
    let width = map[0].len() as i32;
    let height = map.len() as i32;

    let mut count = 0;
    for y in 0..height-1 {
        for x in 0..width-1 {
            if map[y as usize][x as usize] != '#' {
                continue;
            }

            let dx = width - 1 - x;
            let dy = height - 1 - y;
            let max = if dx > dy { dx } else { dy };
            for size in 1..=max {
                for dy in 0..size as i32 {
                    let dx = size - dy;
                    let x1 = x + dx;
                    let y1 = y + dy;
                    let x2 = x-dy;
                    let y2 = y + dx;
                    let x3 = x + dx - dy;
                    let y3 = y + dy + dx;

                    if x1 < 0 || x1 >= width ||
                       x2 < 0 || x2 >= width ||
                       x3 < 0 || x3 >= width ||
                       y1 < 0 || y1 >= height ||
                       y2 < 0 || y2 >= height ||
                       y3 < 0 || y3 >= height {
                        continue;
                    }
                    if map[y as usize][x as usize] == '#' && map[y1 as usize][x1 as usize] == '#' && map[y2 as usize][x2 as usize] == '#' && map[y3 as usize][x3 as usize] == '#' {
                        count += 1;
                    }
                }
            }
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
    let input = "#####
#####
#####
#####
#####";
    assert_eq!(30, part1(input));
}

#[test]
fn test_part2() {
    let input = "#######
#######
#######
#######
#######
#######
#######";
    assert_eq!(196, part2(input));
}
