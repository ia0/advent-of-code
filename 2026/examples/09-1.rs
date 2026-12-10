use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader, Read, Write};

use adventofcode::{Coord, EAST, NORTH, SOUTH, WEST};
use anyhow::Result;

fn classify(map: &mut HashMap<Coord, u8>, pos: Coord, dir: Coord, pipe: &[u8]) -> i8 {
    match map.get(&(pos + dir)) {
        Some(b'.') => 0,
        Some(x) if pipe.contains(x) => 1,
        _ => -1,
    }
}

fn decide(map: &mut HashMap<Coord, u8>, pos: Coord) -> bool {
    let north = classify(map, pos, NORTH, b"7|F");
    let east = classify(map, pos, EAST, b"J-7");
    let south = classify(map, pos, SOUTH, b"J|L");
    let west = classify(map, pos, WEST, b"L-F");
    let byte = match (north, east, south, west) {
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
    let mut todo = HashSet::new();
    for (line, y) in BufReader::new(input).lines().zip(0 ..) {
        for (byte, x) in line?.bytes().zip(0 ..) {
            let pos = Coord { x, y };
            assert!(map.insert(pos, byte).is_none());
            if byte == b'.' {
                assert!(todo.insert(pos));
            }
        }
    }
    loop {
        let len = todo.len();
        todo.retain(|&pos| decide(&mut map, pos));
        if todo.len() == len {
            break;
        }
    }
    writeln!(output, "{}", time(&map))?;
    Ok(())
}

adventofcode::main!(solve("examples/09.txt") == "8203509161\n");
