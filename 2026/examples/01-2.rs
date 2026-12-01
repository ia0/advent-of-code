use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};

use anyhow::Result;

fn solve(input: impl Read, mut output: impl Write) -> Result<()> {
    let mut count = HashMap::new();
    for line in BufReader::new(input).lines() {
        let line = line?;
        let value = line.parse::<u64>()?;
        *count.entry(value).or_default() += 1;
    }
    let mut count: Vec<(usize, u64)> = count.into_iter().map(|(x, y)| (y, x)).collect();
    count.sort();
    count.reverse();
    let total = count.pop().unwrap().1 * count.pop().unwrap().1 * count.pop().unwrap().1;
    writeln!(output, "{total}")?;
    Ok(())
}

adventofcode::main!(solve("examples/01.txt") == "158870400\n");
