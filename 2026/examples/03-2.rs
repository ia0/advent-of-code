use std::collections::HashSet;
use std::io::{BufRead, BufReader, Read, Write};

use adventofcode::Coord;
use anyhow::Result;

fn solve(input: impl Read, mut output: impl Write) -> Result<()> {
    let mut map = HashSet::new();
    let mut list = Vec::new();
    for (line, y) in BufReader::new(input).lines().zip(0 ..) {
        for (byte, x) in line?.bytes().zip(0 ..) {
            match byte {
                b'.' => continue,
                b'#' => (),
                _ => unreachable!(),
            }
            list.push(Coord { x, y });
            assert!(map.insert(Coord { x, y }));
        }
    }
    let mut total = 0;
    for i in 2 .. list.len() {
        for j in 1 .. i {
            for k in 0 .. j {
                let ik = list[k] - list[i];
                let ij = list[j] - list[i];
                let square = ik == ij.left() || ik == ij.right();
                total += (square && map.contains(&(list[k] + ij))) as usize;
            }
        }
    }
    writeln!(output, "{total}")?;
    Ok(())
}

adventofcode::main!(solve("examples/03.txt") == "1980\n");
