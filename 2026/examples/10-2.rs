use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::io::{BufRead, BufReader, Read, Write};

use adventofcode::{ADJACENT_PLUS, Coord};
use anyhow::Result;

fn dists(walls: &HashSet<Coord>, a: Coord) -> HashMap<Coord, usize> {
    let mut dists = HashMap::new();
    let mut todo = BinaryHeap::new();
    todo.push((Reverse(0), a));
    let mut visited = HashSet::new();
    while let Some((Reverse(d), a)) = todo.pop() {
        if !visited.insert(a) {
            continue;
        }
        assert!(dists.insert(a, d).is_none());
        for x in ADJACENT_PLUS {
            let a = a + x;
            if walls.contains(&a) {
                continue;
            }
            todo.push((Reverse(d + 1), a));
        }
    }
    dists
}

fn dist(
    walls: &HashSet<Coord>, dists: Vec<HashMap<Coord, usize>>, a: Vec<Coord>, b: Vec<Coord>,
) -> usize {
    let n = dists.len();
    let mut todo = BinaryHeap::new();
    let low = |a: &[Coord]| (0 .. n).map(|i| dists[i][&a[i]]).max().unwrap();
    todo.push((Reverse(low(&a)), 0, a));
    let mut visited = HashSet::new();
    while let Some((Reverse(_), d, a)) = todo.pop() {
        if !visited.insert(a.clone()) {
            continue;
        }
        if a == b {
            return d;
        }
        for x in ADJACENT_PLUS {
            let a: Vec<_> =
                a.iter().map(|&a| if walls.contains(&(a + x)) { a } else { a + x }).collect();
            todo.push((Reverse(d + 1 + low(&a)), d + 1, a));
        }
    }
    unreachable!()
}

fn solve(input: impl Read, mut output: impl Write) -> Result<()> {
    let mut maps = Vec::new();
    let mut lines = BufReader::new(input).lines();
    'main: loop {
        let mut map = HashMap::new();
        for (line, y) in (&mut lines).zip(0 ..) {
            let line = line?;
            if line.is_empty() {
                maps.push(map);
                continue 'main;
            }
            for (byte, x) in line.bytes().zip(0 ..) {
                let pos = Coord { x, y };
                assert!(map.insert(pos, byte).is_none());
            }
        }
        maps.push(map);
        break;
    }
    let mut total = 1;
    for map in maps {
        let mut robots: Vec<_> = map.iter().filter(|&(_, v)| *v == b'@').map(|(k, _)| *k).collect();
        let mut shelts: Vec<_> = map.iter().filter(|&(_, v)| *v == b'S').map(|(k, _)| *k).collect();
        robots.sort();
        shelts.sort();
        assert_eq!(robots.len(), shelts.len());
        let walls = map.iter().filter(|&(_, v)| *v == b'#').map(|(k, _)| *k).collect();
        let dists = shelts.iter().map(|&a| dists(&walls, a)).collect();
        total *= dbg!(dist(&walls, dists, robots, shelts));
    }
    writeln!(output, "{total}")?;
    Ok(())
}

adventofcode::main!(solve("examples/10.txt") == "946033200\n");
