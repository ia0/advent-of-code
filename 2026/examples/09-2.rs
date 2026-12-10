use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader, Read, Write};

use adventofcode::{Coord, EAST, NORTH, SOUTH, UnionFind, WEST};
use anyhow::Result;

fn classify(
    map: &mut HashMap<Coord, u8>, set: &mut UnionFind<Coord>, pos: Coord, dir: Coord, pipe: &[u8],
) -> i8 {
    match map.get(&(pos + dir)) {
        Some(b'.') if 1 < set.roots().count() && set.find(pos) == set.find(pos + dir) => -1,
        Some(b'.') => 0,
        Some(x) if pipe.contains(x) => 1,
        _ => -1,
    }
}

fn connect(set: &mut UnionFind<Coord>, pos: Coord, byte: u8) {
    let dirs = match byte {
        b'|' => [NORTH, SOUTH],
        b'-' => [EAST, WEST],
        b'F' => [SOUTH, EAST],
        b'7' => [SOUTH, WEST],
        b'L' => [NORTH, EAST],
        b'J' => [NORTH, WEST],
        _ => return,
    };
    for dir in dirs {
        set.union(pos, pos + dir);
    }
}

fn decide(map: &mut HashMap<Coord, u8>, set: &mut UnionFind<Coord>, pos: Coord) -> bool {
    let north = classify(map, set, pos, NORTH, b"7|F");
    let east = classify(map, set, pos, EAST, b"J-7");
    let south = classify(map, set, pos, SOUTH, b"J|L");
    let west = classify(map, set, pos, WEST, b"L-F");
    let byte = match (north, east, south, west) {
        (1, 1, 1, _) | (1, 1, _, 1) | (1, _, 1, 1) | (_, 1, 1, 1) => unreachable!(),
        (-1, -1, -1, _) | (-1, -1, _, -1) | (-1, _, -1, -1) | (_, -1, -1, -1) => unreachable!(),
        (-1, -1, _, _) => Some(b'7'),
        (-1, _, -1, _) => Some(b'-'),
        (-1, _, _, -1) => Some(b'F'),
        (_, -1, -1, _) => Some(b'J'),
        (_, -1, _, -1) => Some(b'|'),
        (_, _, -1, -1) => Some(b'L'),
        (_, _, 1, 1) => Some(b'7'),
        (_, 1, _, 1) => Some(b'-'),
        (_, 1, 1, _) => Some(b'F'),
        (1, _, _, 1) => Some(b'J'),
        (1, _, 1, _) => Some(b'|'),
        (1, 1, _, _) => Some(b'L'),
        _ => None,
    };
    if let Some(byte) = byte {
        assert_eq!(map.insert(pos, byte), Some(b'.'));
        connect(set, pos, byte);
        return false;
    }
    true
}

fn time(map: &HashMap<Coord, u8>) -> u64 {
    let mut total = 0;
    for (&pos, &byte) in map {
        let value = match byte {
            b'#' | b'.' => 0,
            b'|' => 2,
            b'-' => 3,
            b'F' => 5,
            b'7' => 7,
            b'L' => 11,
            b'J' => 13,
            _ => unreachable!(),
        };
        total += value * (1 + 1000 * pos.x + pos.y) as u64;
    }
    total
}

fn solve(input: impl Read, mut output: impl Write) -> Result<()> {
    let mut map = HashMap::new();
    let mut set = UnionFind::default();
    let mut todo = HashSet::new();
    for (line, y) in BufReader::new(input).lines().zip(0 ..) {
        for (byte, x) in line?.bytes().zip(0 ..) {
            let pos = Coord { x, y };
            assert!(map.insert(pos, byte).is_none());
            connect(&mut set, pos, byte);
            if byte == b'.' {
                assert!(todo.insert(pos));
            }
        }
    }
    loop {
        let len = todo.len();
        todo.retain(|&pos| decide(&mut map, &mut set, pos));
        if todo.len() == len {
            break;
        }
    }
    writeln!(output, "{}", time(&map))?;
    Ok(())
}

adventofcode::main!(solve("examples/09.txt") == "8815062721\n");
