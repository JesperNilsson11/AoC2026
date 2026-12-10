use std::{fs, path::Path};
use std::collections::{HashMap, HashSet};

fn find_robot(grid: &Vec<Vec<char>>) -> Option<(usize, usize)> {
    for y in 0..grid.len() {
        for x in 0..grid[y].len() {
            if grid[y][x] == '@' {
                return Some((x, y));
            }
        }
    }

    None
}

fn find_robots(grid: &mut Vec<Vec<char>>) -> Vec<(usize, usize)> {
    let mut robots = Vec::new();

    for y in 0..grid.len() {
        for x in 0..grid[y].len() {
            if grid[y][x] == '@' {
                robots.push((x, y));
                grid[y][x] = '.';
            }
        }
    }

    robots
}

fn find_goals(grid: &mut Vec<Vec<char>>) -> Vec<(usize, usize)> {
    let mut shelters = Vec::new();

    for y in 0..grid.len() {
        for x in 0..grid[y].len() {
            if grid[y][x] == 'S' {
                shelters.push((x, y));
                grid[y][x] = '.';
            }
        }
    }

    shelters
}

fn bfs(grid: &mut Vec<Vec<char>>, start: (usize, usize)) -> usize {
    let mut seen = HashSet::new();
    let mut queue = Vec::new();

    queue.push(start);
    let mut dist = 0;
    while queue.len() > 0 {
        let mut new_q = Vec::new();

        for c in queue {
            if grid[c.1][c.0] == 'S' {
                grid[c.1][c.0] = 'p';
                return dist;
            }

            if c.0 > 0 && grid[c.1][c.0-1] != '#' {
                if seen.insert((c.0-1, c.1)) {
                    new_q.push((c.0-1, c.1));
                }
            }
            if c.1 > 0 && grid[c.1-1][c.0] != '#' {
                if seen.insert((c.0, c.1-1)) {
                    new_q.push((c.0, c.1-1));
                }
            }
            if c.0 < grid[c.1].len()-1 && grid[c.1][c.0+1] != '#' {
                if seen.insert((c.0+1, c.1)) {
                    new_q.push((c.0+1, c.1));
                }
            }
            if c.1 < grid.len()-1 && grid[c.1+1][c.0] != '#' {
                if seen.insert((c.0, c.1+1)) {
                    new_q.push((c.0, c.1+1));
                }
            }
        }

        dist += 1;
        queue = new_q;
    }

    panic!("not found");
}

fn print_grid(grid: &Vec<Vec<char>>, robots: &Vec<(usize, usize)>, goals: &Vec<(usize, usize)>) {
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            if robots.contains(&(x, y)) {
                print!("@");
            } else if goals.contains(&(x, y)) {
                print!("S");
            } else {
                print!("{}", grid[y][x]);
            }
        }
        println!("");
    }
}

fn bfs2(grid: &mut Vec<Vec<char>>, start: Vec<(usize, usize)>, goals: Vec<(usize, usize)>) -> usize {
    let mut seen = HashSet::new();
    let mut queue = Vec::new();

    queue.push(start);
    let mut dist = 0;
    while queue.len() > 0 {
        let mut new_q = Vec::new();

        for robots in queue {
            let mut safe = true;
            for r in &robots {
                if !goals.contains(r) {
                    safe = false;
                    break;
                }
            }
            if safe {
                return dist;
            }

            let mut new_pos = robots.clone();
            for c in &mut new_pos {
                if c.0 > 0 && grid[c.1][c.0-1] != '#' {
                    c.0 -= 1;
                }
            }
            if seen.insert(new_pos.clone()) {
                new_q.push(new_pos);
            }

            let mut new_pos = robots.clone();
            for c in &mut new_pos {
                if c.1 > 0 && grid[c.1-1][c.0] != '#' {
                    c.1 -= 1;
                }
            }
            if seen.insert(new_pos.clone()) {
                new_q.push(new_pos);
            }
        
            let mut new_pos = robots.clone();
            for c in &mut new_pos {
                if c.1 < grid.len()-1 && grid[c.1+1][c.0] != '#' {
                    c.1 += 1;
                }
            }
            if seen.insert(new_pos.clone()) {
                new_q.push(new_pos);
            }

            let mut new_pos = robots.clone();
            for c in &mut new_pos {
                if c.0 < grid[0].len()-1 && grid[c.1][c.0+1] != '#' {
                    c.0 += 1;
                }
            }
            if seen.insert(new_pos.clone()) {
                new_q.push(new_pos);
            }
        }

        dist += 1;
        queue = new_q;
    }

    panic!("not found");
}

fn part1(input: &str) -> usize {
    let mut maps: Vec<Vec<Vec<char>>> = input.split("\n\n").map(|g| g.lines().map(|r| r.chars().collect()).collect()).collect();

    let mut ans = 1;
    for mut map in maps {
        let mut sum = 0;
        while let Some(c) = find_robot(&map) {
            map[c.1][c.0] = '.';
            let val = bfs(&mut map, c);

            sum += val;
        }
        ans *= sum;
    }

    ans
}

fn part2(input: &str) -> usize {
    let mut maps: Vec<Vec<Vec<char>>> = input.split("\n\n").map(|g| g.lines().map(|r| r.chars().collect()).collect()).collect();

    let mut ans = 1;
    for mut map in maps {
        let mut sum = 0;
        let robots = find_robots(&mut map);
        let goals = find_goals(&mut map);
        let val = bfs2(&mut map, robots, goals);
        ans *= val;
    }

    ans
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
    assert_eq!(48384, part1(&input));
}

#[test]
fn test_part2() {
    let file = file!();
    let nr = (&Path::new(file).file_stem().unwrap().to_str().unwrap()[3..])
        .parse::<i32>()
        .unwrap_or(0);
    let input = fs::read_to_string("test".to_string() + &nr.to_string() + ".txt").unwrap();
    assert_eq!(11424, part2(&input));
}
