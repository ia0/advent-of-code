use std::io::{BufRead, BufReader, Read, Write};
use std::ops::Range;

use adventofcode::Intervals;
use anyhow::Result;

#[derive(Debug)]
enum Op {
    Add(i64),
    Sub(i64),
}

impl Op {
    fn eval(&self, acc: &Range<i64>) -> Range<i64> {
        match self {
            Op::Add(val) => acc.start - val .. acc.end - val,
            Op::Sub(val) => val + 1 - acc.end .. val + 1 - acc.start,
        }
    }
}

#[derive(Debug)]
enum Cond {
    Lt(i64),
    Gt(i64),
}

impl Cond {
    fn outside(&self, acc: &Range<i64>) -> Range<i64> {
        match self {
            Cond::Lt(val) => std::cmp::max(acc.start, *val) .. acc.end,
            Cond::Gt(val) => acc.start .. std::cmp::min(val + 1, acc.end),
        }
    }

    fn inside(&self, acc: &Range<i64>) -> Range<i64> {
        match self {
            Cond::Lt(val) => acc.start .. std::cmp::min(*val, acc.end),
            Cond::Gt(val) => std::cmp::max(val + 1, acc.start) .. acc.end,
        }
    }
}

#[derive(Debug)]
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

    fn eval(&self, acc: &Range<i64>) -> Vec<Range<i64>> {
        let mut result = Vec::new();
        if let Some(cond) = &self.cond {
            result.push(cond.outside(acc));
        }
        let acc = self.op.eval(acc);
        match &self.cond {
            Some(cond) => result.push(cond.inside(&acc)),
            None => result.push(acc),
        };
        result
    }
}

fn solve(input: impl Read, mut output: impl Write) -> Result<()> {
    let mut prog = Vec::new();
    for line in BufReader::new(input).lines() {
        prog.push(Instr::parse(&line?));
    }
    prog.reverse();
    let mut accs = Intervals::default();
    accs.insert(2026 .. 2027);
    for instr in prog {
        accs = accs.iter().flat_map(|acc| instr.eval(acc)).collect();
    }
    writeln!(output, "{}", accs.len())?;
    Ok(())
}

adventofcode::main!(solve("examples/11.txt") == "126348086870458\n");
