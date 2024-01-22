use anyhow::{Context, Result};
use std::{collections::BTreeMap, ops::Not, str::FromStr};

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub enum Pulse {
    H,
    L,
}

impl Not for Pulse {
    type Output = Self;
    fn not(self) -> Self::Output {
        match self {
            Pulse::H => Pulse::L,
            Pulse::L => Pulse::H,
        }
    }
}

impl Pulse {
    pub fn is_h(&self) -> bool {
        match self {
            Pulse::H => true,
            _ => false,
        }
    }
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub enum Module {
    FlipFlop(bool),
    Conjunction(BTreeMap<String, Pulse>),
    Broadcast,
}

impl Module {
    pub fn add_input(&mut self, name: &str) {
        match self {
            Self::Conjunction(inputs) => {
                inputs.insert(name.to_owned(), Pulse::L);
            }
            _ => (),
        }
    }
}

impl FromStr for Module {
    type Err = anyhow::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let opcode = s.chars().next().with_context(|| "Empty line.")?;

        match opcode {
            '%' => Ok(Module::FlipFlop(false)),
            '&' => Ok(Module::Conjunction(BTreeMap::new())),
            _ => Ok(Module::Broadcast),
        }
    }
}

pub fn parse_line(s: &str) -> Result<(String, Module, Vec<String>)> {
    let name = s
        .chars()
        .skip_while(|c| !c.is_ascii_alphabetic())
        .take_while(char::is_ascii_alphabetic)
        .collect::<String>();
    let parts = s.split(" -> ").collect::<Vec<_>>();
    let module = parts.get(0).with_context(|| "(TBD)")?.parse::<Module>()?;
    let targets = parts
        .get(1)
        .with_context(|| "(TBD)")?
        .split(", ")
        .map(str::to_owned)
        .collect();

    Ok((name, module, targets))
}
