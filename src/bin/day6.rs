use core::panic;
use std::collections::{HashMap, HashSet};
use std::{format, print, println};
use std::{fs, path::Path};

#[derive(Debug, Clone)]
struct Candidate {
    ids: HashMap<i64, i64>,
    l: Option<i64>,
    u: Option<i64>,
    r: Option<i64>,
    d: Option<i64>,
}

impl Candidate {
    fn new() -> Self {
        Self {
            ids: HashMap::new(),
            l: None,
            u: None,
            r: None,
            d: None,
        }
    }
}

fn print_grid(coord_to_id: &HashMap<(i64, i64), i64>) {
    let mut max_x = 0;
    let mut max_y = 0;
    for k in coord_to_id.keys() {
        if k.0 > max_x {
            max_x = k.0;
        }
        if k.1 > max_y {
            max_y = k.1;
        }
    }
    let mut content = String::new();
    //println!("Grid {}x{}", max_x+1, max_y+1);
    content += &format!("Grid {}x{}\n", max_x+1, max_y+1);
    for y in 0..=max_y {
        for x in 0..=max_x {
            //print!("{:4} ", coord_to_id.get(&(x, y)).unwrap_or(&0));
            content += &format!("{:4} ", coord_to_id.get(&(x, y)).unwrap_or(&0));
        }
        //println!("");
        content += "\n";
    }

    fs::write("output.txt", content).expect("msg");
}

fn part1(input: &str) -> i64 {
    let mut map = HashMap::new();

    for line in input.lines() {
        let (l, mut r) = line.split_once("-").unwrap();
        let lkey: i64 = l.parse().unwrap();

        while let Some((l, rt)) = r.split_once(",") {
            let rval: i64 = l.parse().unwrap();
            map.entry(lkey).or_insert(Vec::new()).push(rval);
            map.entry(rval).or_insert(Vec::new()).push(lkey);
            r = rt;
        }
        let rval: i64 = r.parse().unwrap();
        map.entry(lkey).or_insert(Vec::new()).push(rval);
        map.entry(rval).or_insert(Vec::new()).push(lkey);
    }

    while map.len() > 1 {
        let mut remove = Vec::new();

        for (k, v) in &map {
            if v.len() != 4 {
                remove.push(*k);
            }
        }

        for r in &remove {
            map.remove(r);
        }

        for r in remove {
            for (_, v) in &mut map {
                v.retain(|val| *val != r);
            }
        }
    }

    map.into_keys().next().unwrap()
}

fn part2_old(input: &str) -> i64 {
    let mut map = HashMap::new();
    let mut coord_to_id = HashMap::new();
    //coord_to_id.insert((47,30), 1);
    //coord_to_id.insert((29,59), 2);
    //coord_to_id.insert((56,35), 3);

    for line in input.lines() {
        let (l, mut r) = line.split_once("-").unwrap();
        let lkey: i64 = l.parse().unwrap();

        while let Some((l, rt)) = r.split_once(",") {
            let rval: i64 = l.parse().unwrap();
            map.entry(lkey).or_insert(Vec::new()).push(rval);
            map.entry(rval).or_insert(Vec::new()).push(lkey);
            r = rt;
        }
        let rval: i64 = r.parse().unwrap();
        map.entry(lkey).or_insert(Vec::new()).push(rval);
        map.entry(rval).or_insert(Vec::new()).push(lkey);
    }

    let mut corner = -1;
    for (k, v) in &map {
        if v.len() == 2 {
            corner = *k;
            break;
        }
    }

    let mut id_to_coord = HashMap::new();
    let mut candidates = HashMap::new();
    //id_to_coord.insert(1, (47, 30));
    //id_to_coord.insert(2, (29, 59));
    //id_to_coord.insert(3, (56, 35));
    id_to_coord.insert(corner, (0, 0));
    coord_to_id.insert((0, 0), corner);

    let links = map.remove(&corner).unwrap();

    let r = links[0];
    id_to_coord.insert(r, (1, 0));
    coord_to_id.insert((1, 0), r);
    let mut m = map.remove(&r).unwrap();
    m.retain(|v| *v != corner);

    let e = candidates.entry((2, 0)).or_insert(Candidate::new());
    e.u = Some(-1);
    e.l = Some(r);
    for val in &m {
        *e.ids.entry(*val).or_insert(0) += 1;
    }

    let e = candidates.entry((1, 1)).or_insert(Candidate::new());
    e.u = Some(r);
    for val in m {
        *e.ids.entry(val).or_insert(0) += 1;
    }

    let d = links[1];
    id_to_coord.insert(d, (0, 1));
    coord_to_id.insert((0, 1), d);
    let mut m = map.remove(&d).unwrap();
    m.retain(|v| *v != corner);

    let e = candidates.entry((0, 2)).or_insert(Candidate::new());
    e.l = Some(-1);
    e.u = Some(d);
    for val in &m {
        *e.ids.entry(*val).or_insert(0) += 1;
    }

    let e = candidates.entry((1, 1)).or_insert(Candidate::new());
    e.l = Some(d);
    for val in m {
        *e.ids.entry(val).or_insert(0) += 1;
    }

    //println!("{:?}", candidates);
    println!("{}", map.len());

    let mut already_removed = HashSet::new();

    let mut counter = 0;
    while candidates.len() > 0 {
        let mut remove = (-1, -1);
        let mut id = -1;
        for (coord, candidate) in &candidates {
            if candidate.ids.len() == 1 {
                id = *candidate.ids.iter().next().unwrap().0;
                remove = *coord;

                /*let mut r = candidates.get(&remove).unwrap().clone();
                let mut m = map.get(&id).unwrap().clone();
                let orig_m = m.len();

                if let Some(u) = r.u {
                    m.retain(|val| *val != u);
                }
                if let Some(r) = r.r {
                    m.retain(|val| *val != r);
                }
                if let Some(d) = r.d {
                    m.retain(|val| *val != d);
                }
                if let Some(l) = r.l {
                    m.retain(|val| *val != l);
                }

                let mut nones = 0;
                if r.u.is_none() {
                    nones += 1;
                }
                if r.r.is_none() {
                    nones += 1;
                }
                if r.d.is_none() {
                    nones += 1;
                }
                if r.l.is_none() {
                    nones += 1;
                }

                if orig_m == 3 && nones > m.len() {
                    //println!(
                    //    "{} Skip because of can not determine edge!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!",
                    //    candidates.len()
                    //);
                    id = -1;
                } else {
                    break;
                }*/
                break;
            }
            
            let mut found = false;
            let mut best = 0;
            for (k, v) in &candidate.ids {
                if *v > 1 {
                    //if found {
                    //    println!("coord: {:?}", coord);
                    //    println!("cand ids: {:?}", candidate);
                    //    panic!("how can it already be true");
                    //}
                    if *v == best {
                        found = false;
                        id = -1;
                        continue;
                    }
                    if *v > best {
                        best = *v;
                    }
                    id = *k;
                    remove = *coord;
                    found = true;

                    /*let mut r = candidates.get(&remove).unwrap().clone();
                    let mut m = map.get(&id).unwrap().clone();
                    let orig_m = m.len();

                    if let Some(u) = r.u {
                        m.retain(|val| *val != u);
                    }
                    if let Some(r) = r.r {
                        m.retain(|val| *val != r);
                    }
                    if let Some(d) = r.d {
                        m.retain(|val| *val != d);
                    }
                    if let Some(l) = r.l {
                        m.retain(|val| *val != l);
                    }

                    let mut nones = 0;
                    if r.u.is_none() {
                        nones += 1;
                    }
                    if r.r.is_none() {
                        nones += 1;
                    }
                    if r.d.is_none() {
                        nones += 1;
                    }
                    if r.l.is_none() {
                        nones += 1;
                    }

                    if orig_m == 3 && nones > m.len() {
                        println!(
                            "{} Skip because of can not determine edge!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!",
                            candidates.len()
                        );
                        id = -1;
                        continue;
                    }*/
                    //break;
                }
            }
            if id != -1 {
                break;
            }
        }

        //println!("Counter {}", counter);
        
        println!("Remove id: {} {:?}", id, remove);
        let mut r = candidates.remove(&remove).unwrap();
        let mut m = map.remove(&id).unwrap();
        println!("Remove id: {} {:?}, r: {:?}, m: {:?}", id, remove, r, m);
        //let mut r = candidates.get(&remove).unwrap().clone();
        //let mut m = map.get(&id).unwrap().clone();

        if m.len() == 2 {
            println!("Found corner");
            if r.l == Some(-1) {
                r.d = Some(-1);
            } else if remove.0 == 0 {
                r.r = Some(-1);
                r.u = Some(-1);
            } else if remove.0 == 0 {
                r.l = Some(-1);
                r.d = Some(-1);
            } else {
                r.r = Some(-1);
                r.d = Some(-1);
            }
        }

        let orig_m = m.len();

        if let Some(u) = r.u {
            m.retain(|val| *val != u);
        }
        if let Some(r) = r.r {
            m.retain(|val| *val != r);
        }
        if let Some(d) = r.d {
            m.retain(|val| *val != d);
        }
        if let Some(l) = r.l {
            m.retain(|val| *val != l);
        }

        let mut nones = 0;
        if r.u.is_none() {
            nones += 1;
        }
        if r.r.is_none() {
            nones += 1;
        }
        if r.d.is_none() {
            nones += 1;
        }
        if r.l.is_none() {
            nones += 1;
        }

        if orig_m == 3 && nones > m.len() {
            //println!(
            //    "{} Skip because of can not determine edge!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!",
            //    candidates.len()
            //);
            //continue;
            //println!("This is bad!! id: {} {:?}, r: {:?}, m: {:?}", id, remove, r, m);
        }

        if !already_removed.insert(id) {
            //println!("Already removed {:?}", id_to_coord);
            println!("Already removed ");
            panic!("BAAAAd");
        }

        //let _ = candidates.remove(&remove).unwrap();
        //let _ = map.remove(&id).unwrap();

        if let Some(s) = id_to_coord.insert(id, remove) {
            println!("Not good {:?}", s);
            panic!("very not good");
        }
        coord_to_id.insert(remove, id);
        counter += 1;
        print_grid(&coord_to_id);
        if counter == 1680 {
            println!("done");
        }

        if orig_m == 3 && nones == 3 {
            if r.u.is_some() {
                r.d = Some(-1);
            } else if r.r.is_some() {
                r.l = Some(-1);
            } else if r.d.is_some() {
                r.u = Some(-1);
            } else if r.l.is_some() {
                r.r = Some(-1);
            } else {
                panic!("no somes?");
            }
            nones -= 1;
            println!("After updated nones: {} {:?}, r: {:?}, m: {:?}", id, remove, r, m);
        }

        if nones > m.len() {
            println!("This is bad!! id: {} {:?}, r: {:?}, m: {:?}", id, remove, r, m);
            //println!("m len {} ({}), r: {:?}, m: {:?}", m.len(), orig_m, r, m);
        }
        if orig_m == 3 {
            println!("orig_m == 3 {} ({}), r: {:?}, m: {:?}", m.len(), orig_m, r, m);
        }

        if r.u.is_none() {
            if remove.1 == 0 {
                panic!("Should not add up");
            }
            let e = candidates
                .entry((remove.0, remove.1 - 1))
                .or_insert(Candidate::new());
            e.d = Some(id);
            if let Some(l) = r.l
                && l == -1
            {
                e.l = Some(-1);
            }
            if let Some(r) = r.r
                && r == -1
            {
                e.r = Some(-1);
            }
            for val in &m {
                *e.ids.entry(*val).or_insert(0) += 1;
            }
        }

        if r.d.is_none() {
            let e = candidates
                .entry((remove.0, remove.1 + 1))
                .or_insert(Candidate::new());
            e.u = Some(id);
            if let Some(l) = r.l
                && l == -1
            {
                e.l = Some(-1);
            }
            if let Some(r) = r.r
                && r == -1
            {
                e.r = Some(-1);
            }
            for val in &m {
                *e.ids.entry(*val).or_insert(0) += 1;
            }
        }

        if r.r.is_none() {
            let e = candidates
                .entry((remove.0 + 1, remove.1))
                .or_insert(Candidate::new());
            e.l = Some(id);
            if let Some(u) = r.u
                && u == -1
            {
                e.u = Some(-1);
            }
            if let Some(d) = r.d
                && d == -1
            {
                e.d = Some(-1);
            }
            for val in &m {
                *e.ids.entry(*val).or_insert(0) += 1;
            }
        }

        if r.l.is_none() {
            if remove.0 == 0 {
                panic!("Should not add left");
            }
            let e = candidates
                .entry((remove.0 - 1, remove.1))
                .or_insert(Candidate::new());
            e.r = Some(id);
            if let Some(u) = r.u
                && u == -1
            {
                e.u = Some(-1);
            }
            if let Some(d) = r.d
                && d == -1
            {
                e.d = Some(-1);
            }
            for val in &m {
                *e.ids.entry(*val).or_insert(0) += 1;
            }
        }

        for (_, candidate) in &mut candidates {
            candidate.ids.remove(&id);
        }
    }

    0
}

fn solve_grid(
    mut map: HashMap<i64, Vec<i64>>,
    corner: i64,
    swap: bool,
) -> HashMap<i64, (i64, i64)> {
    let mut id_to_coord = HashMap::new();
    let mut candidates = HashMap::new();
    id_to_coord.insert(corner, (0, 0));

    let links = map.remove(&corner).unwrap();

    let (r, d) = if swap {
        (links[1], links[0])
    } else {
        (links[0], links[1])
    };

    id_to_coord.insert(r, (1, 0));
    let mut m = map.remove(&r).unwrap();
    m.retain(|v| *v != corner);

    let e = candidates.entry((2, 0)).or_insert(Candidate::new());
    e.u = Some(-1);
    e.l = Some(r);
    for val in &m {
        *e.ids.entry(*val).or_insert(0) += 1;
    }

    let e = candidates.entry((1, 1)).or_insert(Candidate::new());
    e.u = Some(r);
    for val in m {
        *e.ids.entry(val).or_insert(0) += 1;
    }

    id_to_coord.insert(d, (0, 1));
    let mut m = map.remove(&d).unwrap();
    m.retain(|v| *v != corner);

    let e = candidates.entry((0, 2)).or_insert(Candidate::new());
    e.l = Some(-1);
    e.u = Some(d);
    for val in &m {
        *e.ids.entry(*val).or_insert(0) += 1;
    }

    let e = candidates.entry((1, 1)).or_insert(Candidate::new());
    e.l = Some(d);
    for val in m {
        *e.ids.entry(val).or_insert(0) += 1;
    }

    while candidates.len() > 0 {
        let mut possible = Vec::new();

        for (coord, candidate) in &candidates {
            if candidate.ids.len() == 1 {
                let id = *candidate.ids.iter().next().unwrap().0;
                let remove = *coord;

                possible.push((remove, id));
            }

            for (k, v) in &candidate.ids {
                if *v > 1 {
                    let id = *k;
                    let remove = *coord;

                    possible.push((remove, id));
                }
            }
        }

        possible.sort_by_key(|k| k.0.0 + k.0.1 * 1000);
        let &(remove, id) = possible.first().unwrap();

        let mut r = candidates.remove(&remove).unwrap();
        let mut m = map.remove(&id).unwrap();

        if m.len() == 2 {
            if r.l == Some(-1) {
                r.d = Some(-1);
            } else if r.u == Some(-1) {
                r.r = Some(-1);
            } else {
                r.r = Some(-1);
                r.d = Some(-1);
            }
        }

        if let Some(u) = r.u {
            m.retain(|&val| val != u);
        }
        if let Some(r) = r.r {
            m.retain(|&val| val != r);
        }
        if let Some(d) = r.d {
            m.retain(|&val| val != d);
        }
        if let Some(l) = r.l {
            m.retain(|&val| val != l);
        }

        for (_, candidate) in &mut candidates {
            candidate.ids.remove(&id);
        }

        id_to_coord.insert(id, remove);

        if r.u.is_none() {
            println!("Should never happen!!");
            let e = candidates
                .entry((remove.0, remove.1 - 1))
                .or_insert(Candidate::new());
            e.d = Some(id);
            if let Some(l) = r.l
                && l == -1
            {
                e.l = Some(-1);
            }
            if let Some(r) = r.r
                && r == -1
            {
                e.r = Some(-1);
            }
            for val in &m {
                *e.ids.entry(*val).or_insert(0) += 1;
            }
        }

        if r.d.is_none() {
            let e = candidates
                .entry((remove.0, remove.1 + 1))
                .or_insert(Candidate::new());
            e.u = Some(id);
            if let Some(l) = r.l
                && l == -1
            {
                e.l = Some(-1);
            }
            if let Some(r) = r.r
                && r == -1
            {
                e.r = Some(-1);
            }
            for val in &m {
                *e.ids.entry(*val).or_insert(0) += 1;
            }
        }

        if r.r.is_none() {
            let e = candidates
                .entry((remove.0 + 1, remove.1))
                .or_insert(Candidate::new());
            e.l = Some(id);
            if let Some(u) = r.u
                && u == -1
            {
                e.u = Some(-1);
            }
            if let Some(d) = r.d
                && d == -1
            {
                e.d = Some(-1);
            }
            for val in &m {
                *e.ids.entry(*val).or_insert(0) += 1;
            }
        }

        if r.l.is_none() {
            let e = candidates
                .entry((remove.0 - 1, remove.1))
                .or_insert(Candidate::new());
            e.r = Some(id);
            if let Some(u) = r.u
                && u == -1
            {
                e.u = Some(-1);
            }
            if let Some(d) = r.d
                && d == -1
            {
                e.d = Some(-1);
            }
            for &val in &m {
                *e.ids.entry(val).or_insert(0) += 1;
            }
        }
    }

    id_to_coord
}

fn part2(input: &str) -> String {
    let mut map = HashMap::new();

    for line in input.lines() {
        let (l, mut r) = line.split_once("-").unwrap();
        let lkey: i64 = l.parse().unwrap();

        while let Some((l, rt)) = r.split_once(",") {
            let rval: i64 = l.parse().unwrap();
            map.entry(lkey).or_insert(Vec::new()).push(rval);
            map.entry(rval).or_insert(Vec::new()).push(lkey);
            r = rt;
        }
        let rval: i64 = r.parse().unwrap();
        map.entry(lkey).or_insert(Vec::new()).push(rval);
        map.entry(rval).or_insert(Vec::new()).push(lkey);
    }

    let mut corners = Vec::new();
    for (&k, v) in &map {
        if v.len() == 2 {
            corners.push(k);
        }
    }

    for swap in [true, false] {
        for &corner in &corners {
            let id_to_coord = solve_grid(map.clone(), corner, swap);

            let mut c1 = *id_to_coord.get(&1).unwrap();
            let mut c2 = *id_to_coord.get(&2).unwrap();
            let mut c3 = *id_to_coord.get(&3).unwrap();

            c1 = (47 - c1.0, 30 - c1.1);
            c2 = (29 - c2.0, 59 - c2.1);
            c3 = (56 - c3.0, 35 - c3.1);

            if c1 == c2 && c2 == c3 {
                let c2026 = id_to_coord.get(&2026).unwrap();
                return format!("{},{}", c2026.0 + c1.0, c2026.1 + c1.1);
            }
        }
    }

    format!("Failed to find answer")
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
    //part2_old(&input);
}

#[test]
fn test_part1() {
    let file = file!();
    let nr = (&Path::new(file).file_stem().unwrap().to_str().unwrap()[3..])
        .parse::<i32>()
        .unwrap_or(0);
    let input = fs::read_to_string("test".to_string() + &nr.to_string() + ".txt").unwrap();
    assert_eq!(6, part1(&input));
}

#[test]
fn test_part2() {
    let file = file!();
    let nr = (&Path::new(file).file_stem().unwrap().to_str().unwrap()[3..])
        .parse::<i32>()
        .unwrap_or(0);
    let input = fs::read_to_string("test".to_string() + &nr.to_string() + ".txt").unwrap();
    assert_eq!("", part2(&input));
}
