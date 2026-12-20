use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::io::{BufRead, BufReader, Read, Write};

use adventofcode::Coord;
use anyhow::Result;

const N: i64 = 19;
const M: i64 = N / 2;
const L: i64 = N - 1;

#[derive(Default)]
struct Room {
    recursive: HashMap<Coord, u8>,
    mundane: HashSet<Coord>,
}

const DIRS: [Coord; 4] =
    [Coord { x: 0, y: M }, Coord { x: M, y: 0 }, Coord { x: M, y: L }, Coord { x: L, y: M }];

fn cross(f: impl Fn(usize, usize) -> Option<usize>) -> HashMap<(usize, usize), usize> {
    let mut result = HashMap::new();
    for i in 1 .. 4 {
        for j in 0 .. i {
            if let Some(d) = f(i, j) {
                assert!(result.insert((i, j), d).is_none());
                assert!(result.insert((j, i), d).is_none());
            }
        }
    }
    result
}

fn recursive(
    room: &HashMap<Coord, u8>, prev: &HashMap<u8, HashMap<(usize, usize), usize>>, a: usize,
    b: usize,
) -> Option<usize> {
    let mut todo = BinaryHeap::new();
    todo.push((Reverse(0), (DIRS[a], a)));
    let mut visited = HashSet::new();
    while let Some((Reverse(d), a)) = todo.pop() {
        if !visited.insert(a) {
            continue;
        }
        if a == (DIRS[b], b) {
            return Some(d);
        }
        for i in 0 .. 4 {
            if let Some(e) = prev[&room[&a.0]].get(&(a.1, i)) {
                todo.push((Reverse(d + e), (a.0, i)));
            }
        }
        let dir = match a.1 {
            0 => Coord { x: -1, y: 0 },
            1 => Coord { x: 0, y: -1 },
            2 => Coord { x: 0, y: 1 },
            3 => Coord { x: 1, y: 0 },
            _ => unreachable!(),
        };
        if room.contains_key(&(a.0 + dir)) {
            todo.push((Reverse(d + 1), (a.0 + dir, a.1 ^ 3)));
        }
    }
    None
}

fn solve(input: impl Read, mut output: impl Write) -> Result<()> {
    let mut rooms = HashMap::new();
    let mut lines = BufReader::new(input).lines();
    loop {
        let line = lines.next().unwrap()?;
        let name = line.strip_prefix("Room \"").unwrap().strip_suffix("\":").unwrap();
        assert_eq!(name.len(), 1);
        let name = name.as_bytes()[0];
        assert!(lines.next().unwrap()?.is_empty());
        let mut room = Room::default();
        for y in 0 .. N {
            let line = lines.next().unwrap()?.into_bytes();
            assert_eq!(line.len(), N as usize);
            for x in 0 .. N {
                let pos = Coord { x, y };
                assert!(room.recursive.insert(pos, line[x as usize]).is_none());
            }
        }
        assert!(lines.next().unwrap()?.is_empty());
        for i in -1 ..= N {
            room.mundane.insert(Coord { x: -1, y: i });
            room.mundane.insert(Coord { x: N, y: i });
            room.mundane.insert(Coord { x: i, y: -1 });
            room.mundane.insert(Coord { x: i, y: N });
        }
        for y in 0 .. N {
            let line = lines.next().unwrap()?.into_bytes();
            assert_eq!(line.len(), N as usize);
            for x in 0 .. N {
                if line[x as usize] != b'.' {
                    assert_eq!(line[x as usize], b'#');
                    let pos = Coord { x, y };
                    assert!(room.mundane.insert(pos));
                }
            }
        }
        assert!(rooms.insert(name, room).is_none());
        match lines.next() {
            None => break,
            Some(line) => assert!(line?.is_empty()),
        }
        assert!(lines.next().unwrap()?.is_empty());
    }
    let mut prev = HashMap::new();
    for (&name, room) in rooms.iter() {
        let dists = cross(|a, b| adventofcode::shortest_dist_plus(&room.mundane, DIRS[a], DIRS[b]));
        assert!(prev.insert(name, dists).is_none());
    }
    for _ in 0 .. 8 {
        let mut next = HashMap::new();
        for (&name, room) in rooms.iter() {
            let dists = cross(|a, b| recursive(&room.recursive, &prev, a, b));
            assert!(next.insert(name, dists).is_none());
        }
        prev = next;
    }
    writeln!(output, "{}", recursive(&rooms[&b'T'].recursive, &prev, 0, 3).unwrap())?;
    Ok(())
}

adventofcode::main!(solve("examples/12.txt") == "810884065213664\n");
