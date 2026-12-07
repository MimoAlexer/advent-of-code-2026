use crate::Answer;
use std::collections::{HashMap, HashSet};

type Point = (Dyadic, Dyadic);

#[derive(Clone, Copy)]
struct Dyadic {
    numerator: i128,
    shift: u32,
}

impl Dyadic {
    fn combine(self, other: Self, midpoint: bool) -> Result<Self, String> {
        let shift = self.shift.max(other.shift);
        let upscale = |v: Self| {
            2_i128
                .checked_pow(shift - v.shift)
                .and_then(|m| v.numerator.checked_mul(m))
                .ok_or("coordinate overflow")
        };
        let mut n = upscale(self)?
            .checked_add(upscale(other)?)
            .ok_or("coordinate overflow")?;
        let mut shift = shift + u32::from(midpoint);
        while shift > 0 && n % 2 == 0 {
            n /= 2;
            shift -= 1;
        }
        Ok(Self {
            numerator: n,
            shift,
        })
    }
}

enum Rule<'a> {
    Absolute(Point),
    Relative(Point, &'a str),
    Midpoint(&'a str, &'a str),
}

fn point(s: &str) -> Result<Point, String> {
    let (x, y) = s.split_once(',').ok_or("expected two coordinates")?;
    let parse = |v: &str| {
        v.parse()
            .map(|numerator| Dyadic {
                numerator,
                shift: 0,
            })
            .map_err(|_| format!("invalid coordinate {v}"))
    };
    Ok((parse(x)?, parse(y)?))
}

fn resolve<'a>(
    name: &'a str,
    rules: &HashMap<&'a str, Rule<'a>>,
    active: &mut HashSet<&'a str>,
    known: &mut HashMap<&'a str, Point>,
) -> Result<Point, String> {
    if let Some(&p) = known.get(name) {
        return Ok(p);
    }
    if !active.insert(name) {
        return Err(format!("cyclic dependency at {name}"));
    }
    let p = match rules
        .get(name)
        .ok_or_else(|| format!("missing location {name}"))?
    {
        &Rule::Absolute(p) => p,
        &Rule::Relative((dx, dy), from) => {
            let (x, y) = resolve(from, rules, active, known)?;
            (x.combine(dx, false)?, y.combine(dy, false)?)
        }
        &Rule::Midpoint(a, b) => {
            let (ax, ay) = resolve(a, rules, active, known)?;
            let (bx, by) = resolve(b, rules, active, known)?;
            (ax.combine(bx, true)?, ay.combine(by, true)?)
        }
    };
    active.remove(name);
    known.insert(name, p);
    Ok(p)
}

pub fn solve(input: &str, part: u8) -> Answer {
    if part != 1 {
        return Err("Day 7 Part 2 is not implemented".into());
    }
    let mut rules = HashMap::new();
    for line in input.lines().filter(|line| !line.trim().is_empty()) {
        let parts: Vec<_> = line.split_whitespace().collect();
        let (name, rule) = match parts[..] {
            [name, "is", "at", xy] => (name, Rule::Absolute(point(xy)?)),
            [name, "is", xy, "from", base] => (name, Rule::Relative(point(xy)?, base)),
            [name, "is", "between", a, "and", b] => (name, Rule::Midpoint(a, b)),
            _ => return Err(format!("invalid location rule: {line}")),
        };
        if rules.insert(name, rule).is_some() {
            return Err(format!("duplicate rule for {name}"));
        }
    }
    let (x, y) = resolve("SHOVEL", &rules, &mut HashSet::new(), &mut HashMap::new())?;
    if x.shift != 0 || y.shift != 0 {
        return Err("shovel does not have integer coordinates".into());
    }
    Ok(format!("{},{}", x.numerator, y.numerator))
}
