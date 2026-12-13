use std::{fs, path::Path};
use std::collections::{HashMap, HashSet};

use Connection::*;
use Dir::*;

#[derive(PartialEq, Clone, Copy, Debug)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

#[derive(PartialEq, Debug)]
enum Connection {
    Strong,
    Weak,
    No,
}

#[derive(Debug)]
struct Junction {
    u: Connection,
    d: Connection,
    l: Connection,
    r: Connection,
}

fn get_junction(grid: &Vec<Vec<char>>, x: usize, y: usize) -> Junction {
    let mut j = Junction{u: No, d: No, l: No, r: No};

    let w = grid[0].len();
    let h = grid.len();

    if x > 0 {
        j.l = connects_right(grid[y][x-1]);
    }
    if x < w - 1 {
        j.r = connects_left(grid[y][x+1]);
    }
    if y > 0 {
        j.u = connects_down(grid[y-1][x]);
    }
    if y < h - 1 {
        j.d = connects_up(grid[y+1][x]);
    }

    j
}

fn connects_right(c: char) -> Connection {
    match c {
        '-' | 'F' | 'L' => Strong,
        '.' => Weak,
        _ => No,
    }
}

fn connects_left(c: char) -> Connection {
    match c {
        '-' | 'J' | '7' => Strong,
        '.' => Weak,
        _ => No,
    }
}

fn connects_up(c: char) -> Connection {
    match c {
        '|' | 'J' | 'L' => Strong,
        '.' => Weak,
        _ => No,
    }
}

fn connects_down(c: char) -> Connection {
    match c {
        '|' | '7' | 'F' => Strong,
        '.' => Weak,
        _ => No,
    }
}

fn deduce_trace(j: Junction) -> Option<char> {
    if j.u == Strong && j.d == Strong || (j.l == No && j.r == No && j.u != No && j.d != No) {
        return Some('|');
    }
    if (j.l == Strong && j.r == Strong) || (j.u == No && j.d == No && j.r != No && j.l != No) {
        return Some('-');
    }
    if j.d == Strong && j.r == Strong || (j.l == No && j.u == No && j.d != No && j.r != No) {
        return Some('F');
    }
    if j.d == Strong && j.l == Strong || (j.r == No && j.u == No && j.l != No && j.d != No) {
        return Some('7');
    }
    if j.u == Strong && j.r == Strong || (j.l == No && j.d == No && j.u != No && j.r != No) {
        return Some('L');
    }
    if j.u == Strong && j.l == Strong || (j.d == No && j.r == No && j.l != No && j.u != No) {
        return Some('J');
    }

    return None;
}

fn walk(c: (usize, usize), dir: Dir) -> (usize, usize) {
    match dir {
        Up => (c.0, c.1 - 1),
        Down => (c.0, c.1 + 1),
        Left => (c.0 - 1, c.1),
        Right => (c.0 + 1, c.1),
    }
}

fn get_directions(c: char) -> (Dir, Dir) {
    match c {
        '|' => (Up, Down),
        '-' => (Left, Right),
        'F' => (Right, Down),
        '7' => (Left, Down),
        'L' => (Up, Right),
        'J' => (Left, Up),
        _ => panic!("Invalid char, can not determine direction"),
    }
}

fn new_dir(grid: &Vec<Vec<char>>, c: (usize, usize), dir: Dir) -> Option<Dir> {
    let d = match grid[c.1][c.0] {
        '|' | '-' => dir,
        'F' => if dir == Up { Right } else {Down},
        '7' => if dir == Up { Left } else { Down },
        'L' => if dir == Down { Right } else { Up },
        'J' => if dir == Down { Left } else { Up },
        _ => return None,
    };

    Some(d)
}

fn is_loop(grid: &Vec<Vec<char>>) -> bool {
    let mut obstructions = 0;
    for row in grid {
        for &c in row {
            if c == '.' {
                return false;
            }
            if c == '#' {
                obstructions += 1;
            }
        }
    }
    
    let mut seen = HashSet::new();

    let mut c = (0, 0);
    let mut dir = Right;
    seen.insert(c);
    c = walk(c, dir);

    while let Some(d) = new_dir(grid, c, dir) {
        if !seen.insert(c) {
            break;
        }
        dir = d;
        c = walk(c, dir);
    }

    seen.len() == (grid[0].len() * grid.len() - obstructions)
}

fn print_grid(grid: &Vec<Vec<char>>) {
    for y in 0..grid.len() {
        for x in 0..grid[y].len() {
            print!("{}", grid[y][x]);
        }
        println!("");
    }
    println!("");
}

fn solve(grid: &mut Vec<Vec<char>>) {
    let w = grid[0].len();
    let h = grid.len();

    let mut found = true;
    while found {
        found = false;

        for y in 0..grid.len() {
            for x in 0..grid[y].len() {
                if grid[y][x] != '.' {
                    continue;
                }
                let mut j = Junction{u: No, d: No, l: No, r: No};

                if x > 0 {
                    j.l = connects_right(grid[y][x-1]);
                }
                if x < w - 1 {
                    j.r = connects_left(grid[y][x+1]);
                }
                if y > 0 {
                    j.u = connects_down(grid[y-1][x]);
                }
                if y < h - 1 {
                    j.d = connects_up(grid[y+1][x]);
                }

                if let Some(c) = deduce_trace(j) {
                    grid[y][x] = c;
                    found = true;
                    //print_grid(&grid);
                }
            }
        }    
    }
}

fn calc_value(grid: &Vec<Vec<char>>) -> usize {
    let mut sum = 0;
    for y in 0..grid.len() {
        for x in 0..grid[y].len() {
            let pos = 1 + x * 1000 + y;

            let val = match grid[y][x] {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                '#' => 0,
                '.' => 0,
                _ => panic!("Bad char"),
            };

            sum += pos * val;
        }
    }

    return sum;
}

fn find_possible(grid: &mut Vec<Vec<char>>, x: usize, y: usize) -> Vec<char> {
    let j = get_junction(grid, x, y);

    let mut pos = Vec::new();
    if j.u != No && j.d != No && j.l != Strong && j.r != Strong {
        pos.push('|');
    }
    if j.l != No && j.r != No && j.u != Strong && j.d != Strong {
        pos.push('-');
    }
    if j.r != No && j.d != No && j.u != Strong && j.l != Strong {
        pos.push('F');
    }
    if j.l != No && j.d != No && j.u != Strong && j.r != Strong {
        pos.push('7');
    }
    if j.u != No && j.r != No && j.l != Strong && j.d != Strong {
        pos.push('L');
    }
    if j.l != No && j.u != No && j.d != Strong && j.r != Strong {
        pos.push('J');
    }

    pos
}

fn search(grid: &mut Vec<Vec<char>>, seen: &mut HashSet<(usize, usize)>, depth: usize) -> bool {
    let mut c = (0, 0);
    let mut dir = Up;

    let mut queue = Vec::new();
    loop {
        while let Some(d) = new_dir(grid, c, dir) {
            if !seen.insert(c) {
                break;
            }
            queue.push((c, dir, Vec::new(), false));
            dir = d;
            c = walk(c, dir);
        }
        
        let mut pos = find_possible(grid, c.0, c.1);
        if grid[c.1][c.0] != '.' || pos.is_empty() {
            if is_loop(grid) {
                return true;
            }

            loop {
                let (cc, d, mut pos, placed) = queue.pop().unwrap();
                seen.remove(&cc);
                if placed {
                    grid[cc.1][cc.0] = '.';
                }
                if let Some(val) = pos.pop() {
                    grid[cc.1][cc.0] = val;
                    c = cc;
                    dir = d;
                    queue.push((cc, dir, pos, true));
                    break;
                }
            }
        } else {
            grid[c.1][c.0] = pos.pop().unwrap();
            queue.push((c, dir, pos, true));
        }
    }
}

fn get_end(grid: &Vec<Vec<char>>, mut coord: (usize, usize), mut dir: Dir, seen: &mut HashSet<(usize, usize)>) -> ((usize, usize), Dir) {
    coord = walk(coord, dir);
    while let Some(d) = new_dir(grid, coord, dir) {
        if !seen.insert(coord) {
            panic!("Should not happen");
        }

        dir = d;
        coord = walk(coord, dir);
    }

    (coord, dir)
}

fn dfs(grid: &mut Vec<Vec<char>>, mut coord: (usize, usize), mut dir: Dir) -> Vec<((usize, usize), char, String)> {
    assert!(grid[coord.1][coord.0] == '.');

    let mut results = Vec::new();

    let pos = find_possible(grid, coord.0, coord.1);

    for p in pos {
        grid[coord.1][coord.0] = p;
        let d = new_dir(grid, coord, dir).unwrap();
        let c = walk(coord, d);

        if grid[c.1][c.0] != '.' {
            results.push((coord, p, p.to_string()));
        } else {    
            let r = dfs(grid, c, d);
            for mut rr in r {
                rr.2 = p.to_string() + &rr.2;
                results.push(rr);
            }
        }
        grid[coord.1][coord.0] = '.';
    }

    results
}

fn get_nodes_and_edges(grid: &mut Vec<Vec<char>>) -> HashMap<(usize, usize), (usize, usize)> {
    let mut nodes = HashMap::new();
    let mut seen = HashSet::new();
    let mut add = Vec::new();
    for y in 0..grid.len() {
        for x in 0..grid[y].len() {
            if grid[y][x] == '#' || grid[y][x] == '.' {
                continue;
            }

            if !seen.insert((x,y)) {
                continue;
            }

            let (d1, d2) = get_directions(grid[y][x]);
            let (c1, d1) = get_end(grid, (x,y), d1, &mut seen);
            let (c2, d2) = get_end(grid, (x,y), d2, &mut seen);

            nodes.insert(c1, c2);
            nodes.insert(c2, c1);

            let mut coords = dfs(grid, c1, d1);
            coords.retain(|val| val.0 != c2);
            if coords.len() == 1 {
                let c = coords.pop().unwrap();
                add.push((c.0, c.1));
            } else {
                let c = coords[0].2.chars().next().unwrap();
                let mut same = true;
                for cc in &coords {
                    if cc.2.chars().next().unwrap() != c {
                        same = false;
                        break
                    }
                }
                if same {
                    add.push((c1, c));
                }
            }

            let mut coords = dfs(grid, c2, d2);
            coords.retain(|val| val.0 != c1);
            if coords.len() == 1 {
                let c = coords.pop().unwrap();
                add.push((c.0, c.1));
            } else {
                let c = coords[0].2.chars().next().unwrap();
                let mut same = true;
                for cc in &coords {
                    if cc.2.chars().next().unwrap() != c {
                        same = false;
                        break
                    }
                }
                if same {
                    add.push((c2, c));
                }
            }
        }
    }

    for a in add {
        let c = a.0;
        grid[c.1][c.0] = a.1;
    }

    nodes
}

fn part1(input: &str) -> usize {
    let mut sum = 0;
    let mut grid: Vec<Vec<_>> = input.lines().map(|l| l.chars().collect()).collect();

    let w = grid[0].len();
    let h = grid.len();

    let mut found = true;
    while found {
        found = false;

        for y in 0..grid.len() {
            for x in 0..grid[y].len() {
                if grid[y][x] != '.' {
                    continue;
                }
                let mut j = Junction{u: No, d: No, l: No, r: No};

                if x > 0 {
                    j.l = connects_right(grid[y][x-1]);
                }
                if x < w - 1 {
                    j.r = connects_left(grid[y][x+1]);
                }
                if y > 0 {
                    j.u = connects_down(grid[y-1][x]);
                }
                if y < h - 1 {
                    j.d = connects_up(grid[y+1][x]);
                }

                if let Some(c) = deduce_trace(j) {
                    grid[y][x] = c;
                    found = true;
                    //print_grid(&grid);
                }
            }
        }    
    }


    let mut count = 0;
    let mut obstructions = 0;
    for y in 0..grid.len() {
        for x in 0..grid[y].len() {
            let pos = 1 + x * 1000 + y;

            let val = match grid[y][x] {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                '#' => { obstructions += 1; 0},
                '.' => {count += 1; 0},
                _ => panic!("Bad char"),
            };

            sum += pos * val;
        }
    }

    sum
}

fn calc_dots(grid: &Vec<Vec<char>>) -> usize {
    let mut count = 0;

    for row in grid {
        for &c in row {
            if c == '.' {
                count += 1;
            }
        }
    }

    count
}

fn part2(input: &str) -> usize {
    let mut sum = 0;
    let mut grid: Vec<Vec<_>> = input.lines().map(|l| l.chars().collect()).collect();

    let w = grid[0].len();
    let h = grid.len();
    
    solve(&mut grid);
    
    let mut prev = 100000;
    let mut iter = 0;
    while let current = calc_dots(&grid) && current < prev {
        if is_loop(&grid) {
            break;
        }
        let nodes = get_nodes_and_edges(&mut grid);
        iter += 1;
        prev = current;
        solve(&mut grid);
    }
    let mut seen = HashSet::new();
    search(&mut grid, &mut seen, 0);

    calc_value(&grid)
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
    assert_eq!(50104, part1("F-7
|#|
L-J"));
    assert_eq!(290521, part1("...#..
......
F...F.
L..7..
......
...#.."));
}

#[test]
fn test_part2() {
    let file = file!();
    assert_eq!(662985, part2("...#..
......
F...F.
L..7..
......
...#.."));

    assert_eq!(2663193, part2("..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
.........."));
}
