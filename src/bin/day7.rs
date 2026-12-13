use std::{fs, path::Path};
use std::collections::{HashMap,HashSet};
use rand::Rng;

use Instruction::*;

#[derive(Debug, Clone)]
enum Instruction {
    From(String, String, (i128, i128)),
    Between(String, (String, String)),
    Same(String, String),
}

#[derive(Debug)]
struct Equation {
    coeff: Vec<(String, i128)>,
    ans: (i128, i128),
}

fn gcd(mut n1: i128, mut n2: i128) -> i128 {
    while n2 != 0 {
        (n1, n2) = (n2, n1 % n2);
    }

    n1
}

fn print_instructions(instructions: Vec<Instruction>, map: &HashMap<String, (i128,i128)>) {
    for i in instructions {
        match i {
            From(src, dst, (x, y)) => {
                let mut s = src.to_string();
                let mut d = dst.to_string();
                if let Some(c) = map.get(&src) {
                    s = format!("{:?}", c);
                }
                if let Some(c) = map.get(&dst) {
                    d = format!("{:?}", c);
                }
                println!("From: {} -> {} = {},{}", s, d, x, y); 
            }
            Between(src, (dst1, dst2)) => {
                let mut s = src.to_string();
                let mut d1 = dst1.to_string();
                let mut d2 = dst2.to_string();
                if let Some(c) = map.get(&src) {
                    s = format!("{:?}", c);
                }
                if let Some(c) = map.get(&dst1) {
                    d1 = format!("{:?}", c);
                }
                if let Some(c) = map.get(&dst2) {
                    d2 = format!("{:?}", c);
                }
                println!("Between: {} = {} and {} ", s, d1, d2);
            }
            Same(s1, s2) => {
                let mut s1 = s1.to_string();
                let mut s2 = s2.to_string();
                if let Some(c) = map.get(&s1) {
                    s1 = format!("{:?}", c);
                }
                if let Some(c) = map.get(&s2) {
                    s2 = format!("{:?}", c);
                }
                println!("Same: {} {} ", s1, s2);
            }
        }
    }
}

fn part1(input: &str) -> i128 {
    let mut instructions = Vec::new();
    let mut map: HashMap<String, (i128, i128)> = HashMap::new();

    for line in input.lines() {
        let words: Vec<_> = line.split_whitespace().collect();
        assert_eq!(words[1], "is");

        if words[2] == "at" {
            let (l, r) = words[3].split_once(",").unwrap();
            let l: i128 = l.parse().unwrap();
            let r: i128 = r.parse().unwrap();
            map.insert(words[0].into(), (l,r));
        } else if words[2] == "between" {
            assert_eq!(words[4], "and");
            instructions.push(Between(words[0].into(), (words[3].into(), words[5].into())));
        } else {
            assert_eq!(words[3], "from");
            let (l, r) = words[2].split_once(",").unwrap();
            let x: i128 = l.parse().unwrap();
            let y: i128 = r.parse().unwrap();
            instructions.push(From(words[0].into(), words[4].into(), (x, y)));
        }
    }

    while instructions.len() > 0 {
        let mut index = usize::MAX;
        for i in 0..instructions.len() {
            match &instructions[i] {
                From(src, dst, (x, y)) => {
                    if let Some(c) = map.get(dst) {
                        let x = c.0 + x;
                        let y = c.1 + y;
                        map.insert(src.clone(), (x, y));
                        index = i;
                        break;
                    }
                }
                Between(src, (dst1, dst2)) => {
                    if let Some(c1) = map.get(dst1) && let Some(c2) = map.get(dst2) {
                        let x = (c1.0 + c2.0) / 2;
                        let y = (c1.1 + c2.1) / 2;
                        map.insert(src.clone(), (x, y));
                        index = i;
                        break;
                    }
                }
                _ => (),
            }
        }

        if let Some(c) = map.get("SHOVEL") {
            println!("SHOVEL: {:?}", c);
            break;
        }

        instructions.remove(index);
    }

    0
}

fn process_instructions(instructions: &mut Vec<Instruction>, map: &mut HashMap<String, (i128, i128)>) {
    while instructions.len() > 0 {
        let mut index = usize::MAX;
        for i in 0..instructions.len() {
            match &instructions[i] {
                From(src, dst, (x, y)) => {
                    if let Some(c) = map.get(dst) {
                        let x = c.0 + x;
                        let y = c.1 + y;
                        //println!("Added: {} = {},{}", src, x, y);
                        map.insert(src.clone(), (x, y));
                        index = i;
                        break;
                    }

                    if let Some(c) = map.get(src) {
                        let x = c.0 - x;
                        let y = c.1 - y;
                        map.insert(dst.clone(), (x, y));
                        index = i;
                        break;
                    }
                }
                Between(src, (dst1, dst2)) => {
                    if let Some(c1) = map.get(dst1) && let Some(c2) = map.get(dst2) {
                        let x = (c1.0 + c2.0) / 2;
                        let y = (c1.1 + c2.1) / 2;
                        map.insert(src.clone(), (x, y));
                        index = i;
                        break;
                    } else if let Some(c1) = map.get(dst1) && let Some(c2) = map.get(src) {
                        let x = c2.0 * 2 - c1.0;
                        let y = c2.1 * 2 - c1.1;
                        map.insert(dst2.clone(), (x, y));
                        index = i;
                        break;
                    } else if let Some(c1) = map.get(dst2) && let Some(c2) = map.get(src) {
                        let x = c2.0 * 2 - c1.0;
                        let y = c2.1 * 2 - c1.1;
                        map.insert(dst1.clone(), (x, y));
                        index = i;
                        break;
                    }
                }
                Same(s1, s2) => {
                    if let Some(c) = map.get(s1) {
                        map.insert(s2.into(), *c);
                        index = i;
                        break;
                    }
                    if let Some(c) = map.get(s2) {
                        map.insert(s1.into(), *c);
                        index = i;
                        break;
                    }
                }
            }
        }

        if let Some(c) = map.get("X") {
            println!("X: {:?}", c);
        }

        if index == usize::MAX {
            //println!("Did not find any instruction to remove");
            //print_instructions(instructions.clone(), &map);
            break;
        }
        
        instructions.remove(index);
    }
}

fn solve_equations(instructions: &mut Vec<Instruction>, map: &mut HashMap<String, (i128, i128)>) {
    let mut equations = Vec::new();
    for i in instructions {
        match i {
            Same(s1, s2) => {
                equations.push(Equation { coeff: vec![(s1.clone(), 1), (s2.clone(), 1)], ans: (0, 0)});
            }
            From(src, dst, (x, y)) => {
                equations.push(Equation { coeff: vec![(src.clone(), 1), (dst.clone(), -1)], ans: (*x, *y)});
            }
            Between(src, (dst1, dst2)) => {
                if let Some(c) = map.get(src) {
                    equations.push(Equation { coeff: vec![(dst1.clone(), 1), (dst2.clone(), 1)], ans: (c.0*2, c.1*2)});
                } else if let Some(c) = map.get(dst1) {
                    equations.push(Equation { coeff: vec![(src.clone(), 2), (dst2.clone(), -1)], ans: *c});
                } else if let Some(c) = map.get(dst2) {
                    equations.push(Equation { coeff: vec![(src.clone(), 2), (dst1.clone(), -1)], ans: *c});
                } else {
                    equations.push(Equation { coeff: vec![(src.clone(), 2), (dst1.clone(), -1), (dst2.clone(), -1)], ans: (0, 0)});
                }
            }
        }
    }

    let mut simplified = true;
    while equations.len() > 1 {
        simplified = false;
        let mut new_eqs = Vec::new();
        for eq in &mut equations {
            eq.coeff.retain(|t| t.1 != 0);
        }
        let mut eq = equations.remove(rand::random_range(0..equations.len()));
        for e in equations {
            let mut mul = 0;
            
            for var in &e.coeff {
                if var.0 == eq.coeff[0].0 {
                    mul = var.1;
                    break;
                }
            }

            if mul == 0 {
                new_eqs.push(e);
                continue;
            }

            let mul2 = eq.coeff[0].1;
            let g = gcd(mul, mul2);
            let mul2 = g / mul2;
            let mul = -g / mul;
            let mut new_e = Equation { coeff: Vec::new(), ans: (0,0)};
            new_e.ans = (mul2 * e.ans.0 + mul * eq.ans.0, mul2 * e.ans.1 + mul * eq.ans.1);
            for c in &eq.coeff {
                let mut found = false;
                for var in &e.coeff {
                    if c.0 == var.0 {
                        found = true;
                        let val = c.1 * mul + var.1 * mul2;
                        if val != 0 {
                            new_e.coeff.push((c.0.clone(), val));
                        }
                        break;
                    }
                }

                if !found {
                    new_e.coeff.push((c.0.clone(), c.1 * mul));
                }
            }

            for var in &e.coeff {
                let mut found = false;
                for c in &eq.coeff {
                    if c.0 == var.0 {
                        found = true;
                        break;
                    }
                }

                if !found {
                    new_e.coeff.push((var.0.clone(), var.1 * mul2));
                }
            }
            
            simplified = true;

            if new_e.coeff.len() == 1 {
                if new_e.coeff[0].1 == 0 {
                    continue;
                }
                if new_e.ans.0 % new_e.coeff[0].1 != 0 {
                    panic!("Not integer");
                }
                if new_e.ans.1 % new_e.coeff[0].1 != 0 {
                    panic!("Not integer");
                }
                let x = new_e.ans.0 / new_e.coeff[0].1;
                let y = new_e.ans.1 / new_e.coeff[0].1;
                map.insert(new_e.coeff[0].0.clone(), (x,y));
                continue;
            }
            if new_e.coeff.len() > 0 {
                new_eqs.push(new_e);
            }
        }
        equations = new_eqs;
    }
}

fn part2(input: &str) -> i128 {
    let mut instructions = Vec::new();
    let mut map: HashMap<String, (i128, i128)> = HashMap::new();
    let mut unique = HashSet::new();

    for line in input.lines() {
        let words: Vec<_> = line.split_whitespace().collect();
        assert_eq!(words[1], "is");

        if words[2] == "at" {
            let (l, r) = words[3].split_once(",").unwrap();
            let l: i128 = l.parse().unwrap();
            let r: i128 = r.parse().unwrap();
            map.insert(words[0].into(), (l,r));
            unique.insert(words[0].to_string());
        } else if words[2] == "between" {
            assert_eq!(words[4], "and");
            instructions.push(Between(words[0].into(), (words[3].into(), words[5].into())));
            unique.insert(words[0].into());
            unique.insert(words[3].into());
            unique.insert(words[5].into());
        } else {
            assert_eq!(words[3], "from");
            let (l, r) = words[2].split_once(",").unwrap();
            let x: i128 = l.parse().unwrap();
            let y: i128 = r.parse().unwrap();
            instructions.push(From(words[0].into(), words[4].into(), (x, y)));
            unique.insert(words[0].into());
            unique.insert(words[4].into());
        }
    }


    for i in 0..instructions.len() - 1 {
        for j in i+1..instructions.len() {
            if let From(src, dst, (x,y)) = &instructions[i] {
                if *x == 0 && *y == 0 {
                    instructions.push(Same(src.into(), dst.into()));
                }
            }
                
            if let Between(src1, (dst11, dst12)) = &instructions[i] && let Between(src2, (dst21, dst22)) = &instructions[j] {
                if dst11 == dst21 && dst12 == dst22 ||
                dst12 == dst21 && dst11 == dst22 {
                    instructions.push(Same(src1.into(), src2.into()));
                }
            }
        }
    }

    let mut prev = 0;
    while prev != map.len() {
        prev = map.len();
        process_instructions(&mut instructions, &mut map);
        solve_equations(&mut instructions, &mut map);
    }
    println!("len: {}, left: {}, done: {}", unique.len(), instructions.len(), map.len());

    if let Some(c) = map.get("X") {
        println!("X: {:?}", c);
    }

    0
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
    assert_eq!(1, part1(&input));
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
