use std::io::{BufRead, BufReader, Read, Write};

use anyhow::Result;

enum Op {
    Add(i64),
    Sub(i64),
}

impl Op {
    fn eval(self, acc: &mut i64) {
        *acc = match self {
            Op::Add(val) => *acc + val,
            Op::Sub(val) => val - *acc,
        };
    }
}

enum Cond {
    Lt(i64),
    Gt(i64),
}

impl Cond {
    fn eval(self, acc: i64) -> bool {
        match self {
            Cond::Lt(val) => acc < val,
            Cond::Gt(val) => val < acc,
        }
    }
}

struct Instr {
    op: Op,
    cond: Option<Cond>,
}

impl Instr {
    fn parse(input: &str) -> Self {
        let input = input.strip_prefix("acc = ").unwrap();
        let (input, cond) = match input.split_once(" if ") {
            Some((input, cond)) => {
                if let Some(val) = cond.strip_prefix("acc < ") {
                    (input, Some(Cond::Lt(val.parse().unwrap())))
                } else {
                    let val = cond.strip_prefix("acc > ").unwrap();
                    (input, Some(Cond::Gt(val.parse().unwrap())))
                }
            }
            None => (input, None),
        };
        let op = if let Some(val) = input.strip_prefix("acc + ") {
            Op::Add(val.parse().unwrap())
        } else {
            let val = input.strip_suffix(" - acc").unwrap();
            Op::Sub(val.parse().unwrap())
        };
        Instr { op, cond }
    }

    fn eval(self, acc: &mut i64) {
        if self.cond.is_some_and(|x| !x.eval(*acc)) {
            return;
        }
        self.op.eval(acc);
    }
}

fn solve(input: impl Read, mut output: impl Write) -> Result<()> {
    let mut prog = Vec::new();
    for line in BufReader::new(input).lines() {
        prog.push(Instr::parse(&line?));
    }
    let mut acc = 2026;
    for instr in prog {
        instr.eval(&mut acc);
    }
    writeln!(output, "{acc}")?;
    Ok(())
}

adventofcode::main!(solve("examples/11.txt") == "1475537180\n");
