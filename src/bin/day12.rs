use std::collections::{HashMap, HashSet};
use std::{fs, path::Path};

use crate::Dir::*;

#[derive(PartialEq, Eq, Hash, Clone, Copy, PartialOrd, Ord, Debug)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

#[derive(PartialEq, Default, Clone)]
struct Room {
    recursive: Vec<Vec<char>>,
    mundane: Vec<Vec<char>>,

    left_to_right: Option<usize>,
    left_to_up: Option<usize>,
    left_to_down: Option<usize>,
    up_to_right: Option<usize>,
    up_to_down: Option<usize>,
    down_to_right: Option<usize>,

    recursive_cost: HashMap<((usize, usize, Dir), (usize, usize, Dir)), usize>,
    recursive_cost2: Vec<HashMap<((usize, usize, Dir), (usize, usize, Dir)), usize>>,
}

impl Room {
    fn new() -> Self {
        Self::default()
    }

    fn build_cost(&mut self) {
        let w = self.mundane[0].len();
        let h = self.mundane.len();

        self.left_to_up = bfs(&self.mundane, (0, h / 2), (w / 2, 0));
        self.left_to_right = bfs(&self.mundane, (0, h / 2), (w - 1, h / 2));
        self.left_to_down = bfs(&self.mundane, (0, h / 2), (w / 2, h - 1));
        self.up_to_right = bfs(&self.mundane, (w / 2, 0), (w - 1, h / 2));
        self.up_to_down = bfs(&self.mundane, (w / 2, 0), (w / 2, h - 1));
        self.down_to_right = bfs(&self.mundane, (w / 2, h - 1), (w - 1, h / 2));
    }

    fn recursive_first_level(&mut self, x: usize, y: usize, dir: Dir, map: &HashMap<char, Room>) {
        let mut seen = HashMap::new();
        seen.insert((x, y, dir), 0);

        let w = self.recursive[0].len();
        let h = self.recursive.len();

        let mut queue = vec![(x, y, dir)];
        while queue.len() > 0 {
            queue.sort_by_key(|k| seen.get(k).unwrap());
            queue.reverse();
            queue.dedup();

            let (xx, yy, d) = queue.pop().unwrap();

            let dist = *seen.get(&(xx, yy, d)).unwrap();
            if xx == 0 && d == Left
                || xx == w - 1 && d == Right
                || yy == 0 && d == Up
                || yy == h - 1 && d == Down
            {
                if x != xx || y != yy || dir != d {
                    if self
                        .recursive_cost
                        .insert(((x, y, dir), (xx, yy, d)), dist)
                        .is_some()
                    {
                        panic!("fix");
                    }
                }
            }

            let c = self.recursive[yy][xx];
            let room = map.get(&c).unwrap();
            match d {
                Up => {
                    if yy > 0 {
                        let key = (xx, yy - 1, Down);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + 1 {
                            queue.push(key);
                            *e = dist + 1;
                        }
                    }
                    if let Some(room_dist) = room.up_to_down {
                        let key = (xx, yy, Down);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + room_dist {
                            queue.push(key);
                            *e = dist + room_dist;
                        }
                    }
                    if let Some(room_dist) = room.up_to_right {
                        let key = (xx, yy, Right);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + room_dist {
                            queue.push(key);
                            *e = dist + room_dist;
                        }
                    }
                    if let Some(room_dist) = room.left_to_up {
                        let key = (xx, yy, Left);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + room_dist {
                            queue.push(key);
                            *e = dist + room_dist;
                        }
                    }
                }
                Down => {
                    if yy < h - 1 {
                        let key = (xx, yy + 1, Up);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + 1 {
                            queue.push(key);
                            *e = dist + 1;
                        }
                    }
                    if let Some(room_dist) = room.up_to_down {
                        let key = (xx, yy, Up);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + room_dist {
                            queue.push(key);
                            *e = dist + room_dist;
                        }
                    }
                    if let Some(room_dist) = room.down_to_right {
                        let key = (xx, yy, Right);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + room_dist {
                            queue.push(key);
                            *e = dist + room_dist;
                        }
                    }
                    if let Some(room_dist) = room.left_to_down {
                        let key = (xx, yy, Left);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + room_dist {
                            queue.push(key);
                            *e = dist + room_dist;
                        }
                    }
                }
                Left => {
                    if xx > 0 {
                        let key = (xx - 1, yy, Right);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + 1 {
                            queue.push(key);
                            *e = dist + 1;
                        }
                    }
                    if let Some(room_dist) = room.left_to_up {
                        let key = (xx, yy, Up);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + room_dist {
                            queue.push(key);
                            *e = dist + room_dist;
                        }
                    }
                    if let Some(room_dist) = room.left_to_right {
                        let key = (xx, yy, Right);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + room_dist {
                            queue.push(key);
                            *e = dist + room_dist;
                        }
                    }
                    if let Some(room_dist) = room.left_to_down {
                        let key = (xx, yy, Down);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + room_dist {
                            queue.push(key);
                            *e = dist + room_dist;
                        }
                    }
                }
                Right => {
                    if xx < w - 1 {
                        let key = (xx + 1, yy, Left);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + 1 {
                            queue.push(key);
                            *e = dist + 1;
                        }
                    }
                    if let Some(room_dist) = room.up_to_right {
                        let key = (xx, yy, Up);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + room_dist {
                            queue.push(key);
                            *e = dist + room_dist;
                        }
                    }
                    if let Some(room_dist) = room.left_to_right {
                        let key = (xx, yy, Left);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + room_dist {
                            queue.push(key);
                            *e = dist + room_dist;
                        }
                    }
                    if let Some(room_dist) = room.down_to_right {
                        let key = (xx, yy, Down);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + room_dist {
                            queue.push(key);
                            *e = dist + room_dist;
                        }
                    }
                }
            }
        }
    }

    fn cost(&mut self, map: &HashMap<char, Room>) {
        for x in 0..self.recursive[0].len() {
            self.recursive_first_level(x, 0, Up, map);
            self.recursive_first_level(x, self.recursive.len() - 1, Down, map);
        }
        for y in 0..self.recursive.len() {
            self.recursive_first_level(0, y, Left, map);
            self.recursive_first_level(self.recursive[y].len() - 1, y, Right, map);
        }
    }

    fn recursive_second_level(&mut self, x: usize, y: usize, dir: Dir, map: &HashMap<char, Room>) {
        let mut seen = HashMap::new();
        seen.insert((x, y, dir), 0);

        let w = self.recursive[0].len();
        let h = self.recursive.len();

        let mut queue = vec![(x, y, dir)];
        while queue.len() > 0 {
            queue.sort_by_key(|k| seen.get(k).unwrap());
            queue.reverse();
            queue.dedup();

            let (xx, yy, d) = queue.pop().unwrap();

            let dist = *seen.get(&(xx, yy, d)).unwrap();
            if xx == 0 && d == Left
                || xx == w - 1 && d == Right
                || yy == 0 && d == Up
                || yy == h - 1 && d == Down
            {
                if x != xx || y != yy || dir != d {
                    if self.recursive_cost2[0]
                        .insert(((x, y, dir), (xx, yy, d)), dist)
                        .is_some()
                    {
                        panic!("fix");
                    }
                }
            }

            let c = self.recursive[yy][xx];
            let room = map.get(&c).unwrap();
            let half = self.recursive.len() / 2;
            let full = self.recursive.len() - 1;
            let up = (half, 0, Up);
            let down = (half, full, Down);
            let right = (full, half, Right);
            let left = (0, half, Left);
            match d {
                Up => {
                    if yy > 0 {
                        let key = (xx, yy - 1, Down);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + 1 {
                            queue.push(key);
                            *e = dist + 1;
                        }
                    }
                    if let Some(room_dist) = room.recursive_cost.get(&(up, down)) {
                        let key = (xx, yy, Down);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + room_dist {
                            queue.push(key);
                            *e = dist + room_dist;
                        }
                    }
                    if let Some(room_dist) = room.recursive_cost.get(&(up, right)) {
                        let key = (xx, yy, Right);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + room_dist {
                            queue.push(key);
                            *e = dist + room_dist;
                        }
                    }
                    if let Some(room_dist) = room.recursive_cost.get(&(up, left)) {
                        let key = (xx, yy, Left);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + room_dist {
                            queue.push(key);
                            *e = dist + room_dist;
                        }
                    }
                }
                Down => {
                    if yy < h - 1 {
                        let key = (xx, yy + 1, Up);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + 1 {
                            queue.push(key);
                            *e = dist + 1;
                        }
                    }
                    if let Some(room_dist) = room.recursive_cost.get(&(up, down)) {
                        let key = (xx, yy, Up);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + room_dist {
                            queue.push(key);
                            *e = dist + room_dist;
                        }
                    }
                    if let Some(room_dist) = room.recursive_cost.get(&(right, down)) {
                        let key = (xx, yy, Right);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + room_dist {
                            queue.push(key);
                            *e = dist + room_dist;
                        }
                    }
                    if let Some(room_dist) = room.recursive_cost.get(&(left, down)) {
                        let key = (xx, yy, Left);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + room_dist {
                            queue.push(key);
                            *e = dist + room_dist;
                        }
                    }
                }
                Left => {
                    if xx > 0 {
                        let key = (xx - 1, yy, Right);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + 1 {
                            queue.push(key);
                            *e = dist + 1;
                        }
                    }
                    if let Some(room_dist) = room.recursive_cost.get(&(left, up)) {
                        let key = (xx, yy, Up);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + room_dist {
                            queue.push(key);
                            *e = dist + room_dist;
                        }
                    }
                    if let Some(room_dist) = room.recursive_cost.get(&(left, right)) {
                        let key = (xx, yy, Right);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + room_dist {
                            queue.push(key);
                            *e = dist + room_dist;
                        }
                    }
                    if let Some(room_dist) = room.recursive_cost.get(&(left, down)) {
                        let key = (xx, yy, Down);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + room_dist {
                            queue.push(key);
                            *e = dist + room_dist;
                        }
                    }
                }
                Right => {
                    if xx < w - 1 {
                        let key = (xx + 1, yy, Left);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + 1 {
                            queue.push(key);
                            *e = dist + 1;
                        }
                    }
                    if let Some(room_dist) = room.recursive_cost.get(&(right, up)) {
                        let key = (xx, yy, Up);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + room_dist {
                            queue.push(key);
                            *e = dist + room_dist;
                        }
                    }
                    if let Some(room_dist) = room.recursive_cost.get(&(right, left)) {
                        let key = (xx, yy, Left);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + room_dist {
                            queue.push(key);
                            *e = dist + room_dist;
                        }
                    }
                    if let Some(room_dist) = room.recursive_cost.get(&(right, down)) {
                        let key = (xx, yy, Down);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + room_dist {
                            queue.push(key);
                            *e = dist + room_dist;
                        }
                    }
                }
            }
        }
    }

    fn cost_second_level(&mut self, map: &HashMap<char, Room>) {
        for x in 0..self.recursive[0].len() {
            self.recursive_second_level(x, 0, Up, map);
            self.recursive_second_level(x, self.recursive.len() - 1, Down, map);
        }
        for y in 0..self.recursive.len() {
            self.recursive_second_level(0, y, Left, map);
            self.recursive_second_level(self.recursive[y].len() - 1, y, Right, map);
        }
    }

    fn cost_x_level(&mut self, map: &HashMap<char, Room>, depth: usize) {
        for x in 0..self.recursive[0].len() {
            self.recursive_x_level(x, 0, Up, map, depth);
            self.recursive_x_level(x, self.recursive.len() - 1, Down, map, depth);
        }
        for y in 0..self.recursive.len() {
            self.recursive_x_level(0, y, Left, map, depth);
            self.recursive_x_level(self.recursive[y].len() - 1, y, Right, map, depth);
        }
    }

    fn recursive_x_level(
        &mut self,
        x: usize,
        y: usize,
        dir: Dir,
        map: &HashMap<char, Room>,
        depth: usize,
    ) {
        let mut seen = HashMap::new();
        seen.insert((x, y, dir), 0);

        let w = self.recursive[0].len();
        let h = self.recursive.len();

        let mut queue = vec![(x, y, dir)];
        while queue.len() > 0 {
            queue.sort_by_key(|k| seen.get(k).unwrap());
            queue.reverse();
            queue.dedup();

            let (xx, yy, d) = queue.pop().unwrap();

            let dist = *seen.get(&(xx, yy, d)).unwrap();
            if xx == 0 && d == Left
                || xx == w - 1 && d == Right
                || yy == 0 && d == Up
                || yy == h - 1 && d == Down
            {
                if x != xx || y != yy || dir != d {
                    if self.recursive_cost2[depth]
                        .insert(((x, y, dir), (xx, yy, d)), dist)
                        .is_some()
                    {
                        panic!("fix");
                    }
                }
            }

            let c = self.recursive[yy][xx];
            let room = map.get(&c).unwrap();
            let half = self.recursive.len() / 2;
            let full = self.recursive.len() - 1;
            let up = (half, 0, Up);
            let down = (half, full, Down);
            let right = (full, half, Right);
            let left = (0, half, Left);
            match d {
                Up => {
                    if yy > 0 {
                        let key = (xx, yy - 1, Down);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + 1 {
                            queue.push(key);
                            *e = dist + 1;
                        }
                    }
                    if let Some(room_dist) = room.recursive_cost2[depth - 1].get(&(up, down)) {
                        let key = (xx, yy, Down);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + room_dist {
                            queue.push(key);
                            *e = dist + room_dist;
                        }
                    }
                    if let Some(room_dist) = room.recursive_cost2[depth - 1].get(&(up, right)) {
                        let key = (xx, yy, Right);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + room_dist {
                            queue.push(key);
                            *e = dist + room_dist;
                        }
                    }
                    if let Some(room_dist) = room.recursive_cost2[depth - 1].get(&(up, left)) {
                        let key = (xx, yy, Left);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + room_dist {
                            queue.push(key);
                            *e = dist + room_dist;
                        }
                    }
                }
                Down => {
                    if yy < h - 1 {
                        let key = (xx, yy + 1, Up);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + 1 {
                            queue.push(key);
                            *e = dist + 1;
                        }
                    }
                    if let Some(room_dist) = room.recursive_cost2[depth - 1].get(&(up, down)) {
                        let key = (xx, yy, Up);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + room_dist {
                            queue.push(key);
                            *e = dist + room_dist;
                        }
                    }
                    if let Some(room_dist) = room.recursive_cost2[depth - 1].get(&(right, down)) {
                        let key = (xx, yy, Right);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + room_dist {
                            queue.push(key);
                            *e = dist + room_dist;
                        }
                    }
                    if let Some(room_dist) = room.recursive_cost2[depth - 1].get(&(left, down)) {
                        let key = (xx, yy, Left);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + room_dist {
                            queue.push(key);
                            *e = dist + room_dist;
                        }
                    }
                }
                Left => {
                    if xx > 0 {
                        let key = (xx - 1, yy, Right);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + 1 {
                            queue.push(key);
                            *e = dist + 1;
                        }
                    }
                    if let Some(room_dist) = room.recursive_cost2[depth - 1].get(&(left, up)) {
                        let key = (xx, yy, Up);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + room_dist {
                            queue.push(key);
                            *e = dist + room_dist;
                        }
                    }
                    if let Some(room_dist) = room.recursive_cost2[depth - 1].get(&(left, right)) {
                        let key = (xx, yy, Right);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + room_dist {
                            queue.push(key);
                            *e = dist + room_dist;
                        }
                    }
                    if let Some(room_dist) = room.recursive_cost2[depth - 1].get(&(left, down)) {
                        let key = (xx, yy, Down);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + room_dist {
                            queue.push(key);
                            *e = dist + room_dist;
                        }
                    }
                }
                Right => {
                    if xx < w - 1 {
                        let key = (xx + 1, yy, Left);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + 1 {
                            queue.push(key);
                            *e = dist + 1;
                        }
                    }
                    if let Some(room_dist) = room.recursive_cost2[depth - 1].get(&(right, up)) {
                        let key = (xx, yy, Up);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + room_dist {
                            queue.push(key);
                            *e = dist + room_dist;
                        }
                    }
                    if let Some(room_dist) = room.recursive_cost2[depth - 1].get(&(right, left)) {
                        let key = (xx, yy, Left);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + room_dist {
                            queue.push(key);
                            *e = dist + room_dist;
                        }
                    }
                    if let Some(room_dist) = room.recursive_cost2[depth - 1].get(&(right, down)) {
                        let key = (xx, yy, Down);
                        let e = seen.entry(key).or_insert(usize::MAX);
                        if *e > dist + room_dist {
                            queue.push(key);
                            *e = dist + room_dist;
                        }
                    }
                }
            }
        }
    }
}

fn recursive_cost(map: &mut HashMap<char, Room>) {
    let mundane_map = map.clone();
    for (k, v) in map.iter_mut() {
        v.cost(&mundane_map);
    }
}

fn recursive_cost2(map: &mut HashMap<char, Room>) {
    let mundane_map = map.clone();
    for (k, v) in map.iter_mut() {
        v.recursive_cost2.push(HashMap::new());
        v.cost_second_level(&mundane_map);
    }
}

fn recursive_cost_depth(map: &mut HashMap<char, Room>, depth: usize) {
    let mundane_map = map.clone();
    for (k, v) in map.iter_mut() {
        v.recursive_cost2.push(HashMap::new());
        v.cost_x_level(&mundane_map, depth);
    }
}

fn bfs(grid: &Vec<Vec<char>>, start: (usize, usize), target: (usize, usize)) -> Option<usize> {
    let mut seen = HashSet::new();
    seen.insert(start);

    let w = grid[0].len();
    let h = grid.len();

    let mut queue = vec![start];
    let mut dist = 0;
    while queue.len() > 0 {
        let mut new_q = Vec::new();

        for q in queue {
            if q == target {
                return Some(dist);
            }

            if q.0 > 0 && grid[q.1][q.0 - 1] == '.' && seen.insert((q.0 - 1, q.1)) {
                new_q.push((q.0 - 1, q.1));
            }
            if q.1 > 0 && grid[q.1 - 1][q.0] == '.' && seen.insert((q.0, q.1 - 1)) {
                new_q.push((q.0, q.1 - 1));
            }
            if q.0 < w - 1 && grid[q.1][q.0 + 1] == '.' && seen.insert((q.0 + 1, q.1)) {
                new_q.push((q.0 + 1, q.1));
            }
            if q.1 < h - 1 && grid[q.1 + 1][q.0] == '.' && seen.insert((q.0, q.1 + 1)) {
                new_q.push((q.0, q.1 + 1));
            }
        }

        dist += 1;
        queue = new_q;
    }

    None
}

fn print_grid(grid: &Vec<Vec<char>>) {
    println!("{}x{}", grid[0].len(), grid.len());

    for row in grid {
        for &c in row {
            print!("{}", c);
        }
        println!("");
    }
}

fn part1(input: &str) -> usize {
    let mut iter = input.lines();
    let mut map = HashMap::new();

    while let Some(line) = iter.next() {
        if line == "" {
            continue;
        }

        let room_name = line.chars().nth(6).unwrap();
        let mut room = Room::new();

        assert!(iter.next().unwrap() == "");

        while let Some(l) = iter.next()
            && l != ""
        {
            room.recursive.push(l.chars().collect());
        }
        while let Some(l) = iter.next()
            && l != ""
        {
            room.mundane.push(l.chars().collect());
        }

        room.build_cost();
        if map.insert(room_name, room).is_some() {
            panic!("Duplicate room");
        }
    }

    recursive_cost(&mut map);
    recursive_cost2(&mut map);
    for i in 1..8 {
        recursive_cost_depth(&mut map, i);
    }

    let r = map.get(&'T').unwrap();
    let mut ans = usize::MAX;
    for y1 in 0..r.recursive.len() {
        for y2 in 0..r.recursive.len() {
            if let Some(&c) = r.recursive_cost2[r.recursive_cost2.len() - 1]
                .get(&((0, y1, Left), (r.recursive[y1].len() - 1, y2, Right)))
            {
                if ans > c {
                    ans = c;
                }
            }
        }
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
}

#[test]
fn test_part1() {
    let file = file!();
    let nr = (&Path::new(file).file_stem().unwrap().to_str().unwrap()[3..])
        .parse::<i32>()
        .unwrap_or(0);
    let input = fs::read_to_string("test".to_string() + &nr.to_string() + ".txt").unwrap();
    assert_eq!(19472200, part1(&input));
}
