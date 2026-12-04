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
    let mut total = 0;
    for line in BufReader::new(input).lines() {
        let line = line?;
        total += (1 ..).find(|&x| check(line.as_bytes(), x)).unwrap();
    }
    writeln!(output, "{total}")?;
    Ok(())
}

adventofcode::main!(solve("examples/04.txt") == "7971\n");
