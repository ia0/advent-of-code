use std::io::{BufRead, BufReader, Read, Write};

use anyhow::Result;

fn count(x: &[u8], k: u8) -> usize {
    x.iter().filter(|&&x| x == k).count()
}

fn solve(input: impl Read, mut output: impl Write) -> Result<()> {
    let mut lines = BufReader::new(input).lines();
    let line = lines.next().unwrap()?.into_bytes();
    assert!(lines.next().is_none());
    let mut total = 6 * count(&line, b'r');
    let mut diff = 5;
    for &next in b"oygbv" {
        let c = count(&line, next);
        if c == 0 {
            diff -= 1;
            continue;
        }
        total += diff + 6 * (c - 1);
        diff = 5;
    }
    writeln!(output, "{total}")?;
    Ok(())
}

adventofcode::main!(solve("examples/02.txt") == "6427\n");
