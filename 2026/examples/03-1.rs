use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader, Read, Write};

use adventofcode::Coord;
use anyhow::Result;

fn solve(input: impl Read, mut output: impl Write) -> Result<()> {
    let mut map = HashSet::new();
    let mut xys = HashMap::<_, HashSet<_>>::new();
    let mut yxs = HashMap::<_, HashSet<_>>::new();
    let mut total = 0;
    let empty = HashSet::new();
    for (line, y) in BufReader::new(input).lines().zip(0 ..) {
        for (byte, x) in line?.bytes().zip(0 ..) {
            let pos = Coord { x, y };
            match byte {
                b'.' => continue,
                b'#' => (),
                _ => unreachable!(),
            }
            for &ox in yxs.get(&y).unwrap_or(&empty) {
                for &oy in xys.get(&x).unwrap_or(&empty) {
                    total += (x - ox == y - oy && map.contains(&Coord { x: ox, y: oy })) as usize;
                }
            }
            assert!(xys.entry(x).or_default().insert(y));
            assert!(yxs.entry(y).or_default().insert(x));
            assert!(map.insert(pos));
        }
    }
    writeln!(output, "{total}")?;
    Ok(())
}

adventofcode::main!(solve("examples/03.txt") == "380\n");
