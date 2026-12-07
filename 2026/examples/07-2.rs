use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader, Read, Write};

use adventofcode::Coord;
use anyhow::Result;
use z3::ast::Real;
use z3::{Solver, Symbol};

type Name = String;
enum Equation {
    Eq(Name, Coord),           // a = b
    Diff(Name, Name, Coord),   // a = b + c
    Between(Name, Name, Name), // a = (b + c) / 2
}

fn solve(input: impl Read, mut output: impl Write) -> Result<()> {
    let mut eqs = Vec::new();
    let mut names = HashSet::new();
    for line in BufReader::new(input).lines() {
        let line = line?;
        let (a, e) = line.split_once(" is ").unwrap();
        let a = a.to_string();
        if let Some(x) = e.strip_prefix("at ") {
            names.insert(a.clone());
            eqs.push(Equation::Eq(a, Coord::parse(x, ",").unwrap()));
        } else if let Some((c, b)) = e.split_once(" from ") {
            names.insert(a.clone());
            names.insert(b.to_string());
            eqs.push(Equation::Diff(a, b.to_string(), Coord::parse(c, ",").unwrap()));
        } else {
            let between = e.strip_prefix("between ").unwrap();
            let (b, c) = between.split_once(" and ").unwrap();
            names.insert(a.clone());
            names.insert(b.to_string());
            names.insert(c.to_string());
            eqs.push(Equation::Between(a, b.to_string(), c.to_string()));
        }
    }
    let names: Vec<_> = names.into_iter().collect();
    let mut consts = HashMap::new();
    for name in &names {
        let xy = (
            Real::new_const(Symbol::String(format!("{name}.x"))),
            Real::new_const(Symbol::String(format!("{name}.y"))),
        );
        assert!(consts.insert(name, xy).is_none());
    }
    let solver = Solver::new();
    for eq in eqs {
        match eq {
            Equation::Eq(a, b) => {
                let (ref ax, ref ay) = consts[&a];
                solver.assert(ax.eq(Real::from_rational(b.x, 1)));
                solver.assert(ay.eq(Real::from_rational(b.y, 1)));
            }
            Equation::Diff(a, b, c) => {
                let (ref ax, ref ay) = consts[&a];
                let (ref bx, ref by) = consts[&b];
                solver.assert(ax.eq(bx + Real::from_rational(c.x, 1)));
                solver.assert(ay.eq(by + Real::from_rational(c.y, 1)));
            }
            Equation::Between(a, b, c) => {
                let (ref ax, ref ay) = consts[&a];
                let (ref bx, ref by) = consts[&b];
                let (ref cx, ref cy) = consts[&c];
                solver.assert((ax * Real::from_rational(2, 1)).eq(bx + cx));
                solver.assert((ay * Real::from_rational(2, 1)).eq(by + cy));
            }
        }
    }
    let (x, y) = consts.remove(&"X".to_string()).unwrap();
    let mut sols = solver.solutions([x, y], true);
    let sol = sols.next().unwrap();
    assert!(sols.next().is_none());
    #[allow(clippy::get_first)]
    let (x, x1) = sol.get(0).unwrap().as_rational().unwrap();
    let (y, y1) = sol.get(1).unwrap().as_rational().unwrap();
    assert!(x1 == 1 && y1 == 1);
    writeln!(output, "{x},{y}")?;
    Ok(())
}

adventofcode::main!(solve("examples/07.txt") == "17132,18989\n");
