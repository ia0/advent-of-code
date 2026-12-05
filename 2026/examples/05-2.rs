use std::collections::HashSet;
use std::io::{Read, Write};

use anyhow::Result;

enum Button {
    Push(usize),
    Mul(usize),
    Div(usize),
    Repl(usize, usize),
    Oct,
    Bksp,
}

fn parse(mut x: &str) -> Button {
    x = x.strip_prefix("[").unwrap();
    x = x.strip_suffix("]").unwrap();
    match x {
        "oct" => return Button::Oct,
        "bksp" => return Button::Bksp,
        _ => (),
    }
    if let Some(x) = x.strip_prefix("*") {
        return Button::Mul(x.parse().unwrap());
    }
    if let Some(x) = x.strip_prefix("/") {
        return Button::Div(x.parse().unwrap());
    }
    if let Some((a, b)) = x.split_once("->") {
        return Button::Repl(a.parse().unwrap(), b.parse().unwrap());
    }
    Button::Push(x.parse().unwrap())
}

fn step(button: &Button, mut value: usize) -> usize {
    match *button {
        Button::Push(x) => 10 * value + x,
        Button::Mul(x) => value * x,
        Button::Div(x) => value / x,
        Button::Repl(0, y) if value == 0 => y,
        Button::Repl(x, y) => {
            let mut repl = 0;
            let mut pow = 1;
            while value != 0 {
                let digit = value % 10;
                repl += (if digit == x { y } else { digit }) * pow;
                value /= 10;
                pow *= 10;
            }
            repl
        }
        Button::Oct => {
            let mut octal = 0;
            let mut pow = 1;
            while value != 0 {
                octal += (value % 8) * pow;
                value /= 8;
                pow *= 10;
            }
            octal
        }
        Button::Bksp => value / 10,
    }
}

fn solve(mut input: impl Read, mut output: impl Write) -> Result<()> {
    let mut line = String::new();
    input.read_to_string(&mut line)?;
    let buttons: Vec<_> = line.split_whitespace().map(parse).collect();
    let mut visited = HashSet::new();
    let mut todo = vec![0];
    while let Some(next) = todo.pop() {
        if !visited.insert(next) {
            continue;
        }
        for button in &buttons {
            let next = step(button, next);
            if next < 10000 {
                todo.push(next);
            }
        }
    }
    let total: usize = visited.iter().sum();
    writeln!(output, "{total}")?;
    Ok(())
}

adventofcode::main!(solve("examples/05.txt") == "40020712\n");
