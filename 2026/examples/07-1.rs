use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};

use adventofcode::Coord;
use anyhow::Result;

type Name = String;
enum Node {
    Coord(Coord),
    Diff(Coord, Name),
    Between(Name, Name),
}

impl Node {
    fn parse(input: &str) -> Self {
        if let Some(coord) = input.strip_prefix("at ") {
            return Node::Coord(Coord::parse(coord, ",").unwrap());
        }
        if let Some((coord, name)) = input.split_once(" from ") {
            return Node::Diff(Coord::parse(coord, ",").unwrap(), name.to_string());
        }
        let between = input.strip_prefix("between ").unwrap();
        let (a, b) = between.split_once(" and ").unwrap();
        Node::Between(a.to_string(), b.to_string())
    }
}

fn eval(nodes: &mut HashMap<String, Vec<Node>>, name: String) -> Coord {
    let mut dests = nodes.remove(&name).unwrap();
    assert!(dests.len() == 1);
    let coord = match dests.pop().unwrap() {
        Node::Coord(x) => x,
        Node::Diff(coord, name) => coord + eval(nodes, name),
        Node::Between(a, b) => (eval(nodes, a) + eval(nodes, b)) / 2,
    };
    assert!(nodes.insert(name, vec![Node::Coord(coord)]).is_none());
    coord
}

fn solve(input: impl Read, mut output: impl Write) -> Result<()> {
    let mut nodes = HashMap::<String, Vec<Node>>::new();
    for line in BufReader::new(input).lines() {
        let line = line?;
        let (name, node) = line.split_once(" is ").unwrap();
        nodes.entry(name.to_string()).or_default().push(Node::parse(node));
    }
    let Coord { x, y } = eval(&mut nodes, "SHOVEL".to_string());
    writeln!(output, "{x},{y}")?;
    Ok(())
}

adventofcode::main!(solve("examples/07.txt") == "12663,19080\n");
