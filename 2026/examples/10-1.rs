use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};

use adventofcode::Coord;
use anyhow::Result;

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
        let mut sum = 0;
        for i in 0 .. robots.len() {
            sum += adventofcode::shortest_dist_plus(&walls, robots[i], shelts[i]).unwrap();
        }
        total *= sum;
    }
    writeln!(output, "{total}")?;
    Ok(())
}

adventofcode::main!(solve("examples/10.txt") == "45164500992\n");
