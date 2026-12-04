use std::io::{BufRead, BufReader, Read, Write};

use anyhow::Result;

fn check(code: &[u8], len: usize) -> bool {
    let mut colors = vec![None; len];
    for (i, &color) in code.iter().enumerate() {
        if color == b'?' {
            continue;
        }
        match colors[i % len] {
            ref mut slot @ None => *slot = Some(color),
            Some(slot) if slot != color => return false,
            _ => (),
        }
    }
    true
}

fn solve(input: impl Read, mut output: impl Write) -> Result<()> {
    let mut code = Vec::new();
    for line in BufReader::new(input).lines() {
        code.extend_from_slice(line?.as_bytes());
    }
    let total = (1 ..).find(|&x| check(&code, x)).unwrap();
    writeln!(output, "{total}")?;
    Ok(())
}

adventofcode::main!(solve("examples/04.txt") == "1655\n");
