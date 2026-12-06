use std::collections::{HashMap, HashSet, VecDeque};
use std::io::{BufRead, BufReader, Read, Write};

use adventofcode::Coord;
use anyhow::Result;

fn trans(a: [[i64; 2]; 2], b: [i64; 2], p: Coord) -> Coord {
    let x = a[0][0] * p.x + a[1][0] * p.y + b[0];
    let y = a[0][1] * p.x + a[1][1] * p.y + b[1];
    Coord { x, y }
}

fn check(map: &HashMap<i64, Coord>, cs: &[(i64, Coord); 3], a: [[i64; 2]; 2]) -> Option<[i64; 2]> {
    let a = [[-a[0][0], -a[0][1]], [-a[1][0], -a[1][1]]];
    let bs: Vec<_> = cs.iter().map(|(i, p)| trans(a, [p.x, p.y], map[i])).collect();
    (bs[0] == bs[1] && bs[1] == bs[2]).then_some([bs[0].x, bs[0].y])
}

fn solve(input: impl Read, mut output: impl Write) -> Result<()> {
    let mut graph = HashMap::<i64, HashSet<i64>>::new();
    for line in BufReader::new(input).lines() {
        let line = line?;
        let (a, bs) = line.split_once("-").unwrap();
        let a = a.parse().unwrap();
        for b in bs.split(",").map(|x| x.parse().unwrap()) {
            assert!(graph.entry(a).or_default().insert(b));
            assert!(graph.entry(b).or_default().insert(a));
        }
    }
    let mut map = HashMap::new();
    let (&a, bs) = graph.iter().find(|(_, ys)| ys.len() == 2).unwrap();
    assert!(map.insert(a, Coord { x: 0, y: 0 }).is_none());
    let mut todo: VecDeque<_> = bs.iter().cloned().collect();
    let mut flip = false;
    while let Some(a) = todo.pop_front() {
        if map.contains_key(&a) {
            continue;
        }
        let bs = &graph[&a];
        let n = bs.len();
        let mut cs = Vec::new();
        for &b in bs {
            match map.get(&b) {
                Some(c) => cs.push(c),
                None => todo.push_back(b),
            }
        }
        if cs.len() + 2 < n {
            todo.push_back(a);
            continue;
        }
        let c = match cs.len() {
            1 => {
                if cs[0].x == 0 {
                    if cs[0].y == 0 {
                        if std::mem::replace(&mut flip, true) {
                            Coord { x: 0, y: 1 }
                        } else {
                            Coord { x: 1, y: 0 }
                        }
                    } else {
                        Coord { x: 0, y: cs[0].y + 1 }
                    }
                } else {
                    assert!(cs[0].y == 0);
                    Coord { x: cs[0].x + 1, y: 0 }
                }
            }
            2 => Coord { x: std::cmp::max(cs[0].x, cs[1].x), y: std::cmp::max(cs[0].y, cs[1].y) },
            _ => unreachable!(),
        };
        assert!(map.insert(a, c).is_none())
    }
    let cs =
        [(1, Coord { x: 47, y: 30 }), (2, Coord { x: 29, y: 59 }), (3, Coord { x: 56, y: 35 })];
    let z = 2026;
    for a in [
        [[1, 0], [0, 1]],
        [[1, 0], [0, -1]],
        [[-1, 0], [0, 1]],
        [[-1, 0], [0, -1]],
        [[0, 1], [1, 0]],
        [[0, 1], [-1, 0]],
        [[0, -1], [1, 0]],
        [[0, -1], [-1, 0]],
    ] {
        if let Some(b) = check(&map, &cs, a) {
            let Coord { x, y } = trans(a, b, map[&z]);
            writeln!(output, "{x},{y}")?;
            return Ok(());
        }
    }
    unreachable!();
}

adventofcode::main!(solve("examples/06.txt") == "33,42\n");
