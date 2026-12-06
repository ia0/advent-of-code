use std::collections::{HashMap, HashSet, VecDeque};
use std::io::{BufRead, BufReader, Read, Write};

use adventofcode::{Coord, Frame};
use anyhow::Result;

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
    let frame = Frame::new(map.values().cloned()).unwrap();
    assert!(frame.min == Coord { x: 0, y: 0 });
    let mid = frame.max / 2;
    let (val, _) = map.iter().find(|(_, c)| **c == mid).unwrap();
    writeln!(output, "{val}")?;
    Ok(())
}

adventofcode::main!(solve("examples/06.txt") == "922\n");
