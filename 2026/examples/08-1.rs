use std::io::{BufRead, BufReader, Read, Write};

use anyhow::Result;

fn step(i: usize, pass: &mut String) {
    let mut letters = pass[i - 1 .. 2 * i - 1].to_string();
    unsafe { letters.as_mut_vec() }.reverse();
    pass.push_str(&letters);
}

fn solve(input: impl Read, mut output: impl Write) -> Result<()> {
    let mut lines = BufReader::new(input).lines();
    let mut pass = lines.next().unwrap()?.strip_prefix("Seed: ").unwrap().to_string();
    let beg: usize = lines.next().unwrap()?.strip_prefix("Password start: ").unwrap().parse()?;
    let len: usize = lines.next().unwrap()?.strip_prefix("Password length: ").unwrap().parse()?;
    assert!(pass.is_ascii());
    let beg = beg - 1;
    let end = beg + len;
    let mut i = 1;
    while pass.len() < end {
        step(i, &mut pass);
        i += 1;
    }
    writeln!(output, "{}", &pass[beg .. end])?;
    Ok(())
}

adventofcode::main!(solve("examples/08.txt") == "tbqvkptbqjfqvftb\n");
