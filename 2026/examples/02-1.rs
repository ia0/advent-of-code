use std::io::{BufRead, BufReader, Read, Write};

use anyhow::Result;

fn parse(x: u8) -> usize {
    b"roygbv".iter().position(|y| x == *y).unwrap()
}

fn solve(input: impl Read, mut output: impl Write) -> Result<()> {
    let mut count = 0;
    let mut pos = 0;
    let mut lines = BufReader::new(input).lines();
    for next in lines.next().unwrap()?.bytes() {
        let next = parse(next);
        count += if next <= pos { 6 + next - pos } else { next - pos };
        pos = next;
    }
    assert!(lines.next().is_none());
    writeln!(output, "{count}")?;
    Ok(())
}

adventofcode::main!(solve("examples/02.txt") == "3963\n");
