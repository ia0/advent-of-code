use std::io::{BufRead, BufReader, Read, Write};

use anyhow::Result;

fn step(i: usize, pass: &mut String) {
    let mut letters = pass[i - 1 .. 2 * i - 1].to_string();
    unsafe { letters.as_mut_vec() }.reverse();
    pass.push_str(&letters);
}

fn solve(input: impl Read, mut output: impl Write) -> Result<()> {
    let mut lines = BufReader::new(input).lines();
    let mut seed = lines.next().unwrap()?.strip_prefix("Seed: ").unwrap().to_string();
    let beg: usize = lines.next().unwrap()?.strip_prefix("Password start: ").unwrap().parse()?;
    let len: usize = lines.next().unwrap()?.strip_prefix("Password length: ").unwrap().parse()?;
    assert!(seed.is_ascii());
    let beg = 100000000000000 + beg - 1;
    let end = beg + len;
    let mut hi = 1;
    {
        let mut len = seed.len();
        while len < end {
            len += hi;
            hi += 1;
        }
    }
    let mut i = 1;
    while seed.len() <= 2 * hi {
        step(i, &mut seed);
        i += 1;
    }
    let mut len = seed.len();
    let mut off = 0;
    let mut tail = String::new();
    while len < end {
        len += i;
        if beg <= len {
            if off == 0 {
                off = len - i;
            }
            tail.extend(seed[i - 1 .. 2 * i - 1].chars().rev());
        }
        i += 1;
    }
    writeln!(output, "{}", &tail[beg - off .. end - off])?;
    Ok(())
}

adventofcode::main!(solve("examples/08.txt") == "fkpttfvqjfkpqbqj\n");
