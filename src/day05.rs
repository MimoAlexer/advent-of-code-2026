use std::collections::{HashSet, VecDeque};

enum Button<'a> {
    Append(&'a str),
    Multiply(u128),
    Divide(u128),
    Replace(&'a str, &'a str),
    Octal,
    Backspace,
}

impl<'a> Button<'a> {
    fn parse(label: &'a str) -> Result<Self, String> {
        let invalid = || format!("invalid button: {label}");
        let number = |s: &str| s.parse::<u128>().map_err(|_| invalid());
        match label {
            "oct" => Ok(Self::Octal),
            "bksp" => Ok(Self::Backspace),
            _ => {
                if let Some(n) = label.strip_prefix('*') {
                    Ok(Self::Multiply(number(n)?))
                } else if let Some(n) = label.strip_prefix('/') {
                    let divisor = number(n)?;
                    if divisor == 0 {
                        return Err(invalid());
                    }
                    Ok(Self::Divide(divisor))
                } else if let Some((from, to)) = label.split_once("->") {
                    number(from)?;
                    number(to)?;
                    Ok(Self::Replace(from, to))
                } else {
                    number(label)?;
                    Ok(Self::Append(label))
                }
            }
        }
    }

    fn press(&self, shown: u128) -> Option<u128> {
        match *self {
            Self::Append(s) => format!("{shown}{s}").parse().ok(),
            Self::Multiply(n) => shown.checked_mul(n),
            Self::Divide(n) => Some(shown / n),
            Self::Replace(from, to) => shown.to_string().replace(from, to).parse().ok(),
            Self::Octal => format!("{shown:o}").parse().ok(),
            Self::Backspace => Some(shown / 10),
        }
    }
}

pub(super) fn solve(input: &str, part: u8) -> crate::Answer {
    let mut buttons = Vec::new();
    let mut remaining = input.trim();
    while !remaining.is_empty() {
        let (label, rest) = remaining
            .strip_prefix('[')
            .and_then(|line| line.split_once(']'))
            .ok_or("expected a bracketed button")?;
        buttons.push(Button::parse(label.trim())?);
        remaining = rest.trim_start();
    }

    let mut visited = HashSet::from([0u128]);
    let mut queue = VecDeque::from([(0, 0)]);
    let mut total = 0u128;
    // The first time a value is seen is at its shortest distance.
    while let Some((shown, steps)) = queue.pop_front() {
        total = total.checked_add(shown).ok_or("reachable sum overflow")?;
        if part == 1 && steps == 3 {
            continue;
        }
        for button in &buttons {
            let Some(next) = button.press(shown) else {
                if part == 1 {
                    return Err("display value overflow".into());
                }
                continue;
            };
            if (part == 1 || next <= 9_999) && visited.insert(next) {
                queue.push_back((next, steps + 1));
            }
        }
    }
    Ok(total.to_string())
}
