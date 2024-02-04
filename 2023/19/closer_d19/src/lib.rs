use std::{
    cmp::Ordering,
    collections::HashMap,
    io::{Error, ErrorKind},
    ops::{Index, IndexMut},
    str::FromStr,
};

pub fn parse_data(input: &str) -> Result<(HashMap<String, Flow>, Vec<Part>), Error> {
    let flows = input
        .lines()
        .take_while(|line| !line.is_empty())
        .map(|line| {
            let tokens = line.split(&['{', '}']).collect::<Vec<_>>();
            let name = tokens[0].to_owned();
            let flow = tokens[1].parse::<Flow>().unwrap();
            (name, flow)
        });
    let flows: HashMap<String, Flow> = HashMap::from_iter(flows);

    let parts = input
        .lines()
        .skip_while(|line| !line.is_empty())
        .skip(1)
        .map(|line| line.parse::<Part>().unwrap())
        .collect::<Vec<_>>();

    Ok((flows, parts))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    X,
    M,
    A,
    S,
}

impl FromStr for Category {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "x" => Ok(Self::X),
            "m" => Ok(Self::M),
            "a" => Ok(Self::A),
            "s" => Ok(Self::S),
            _ => Err(Error::new(
                ErrorKind::InvalidInput,
                format!("Category fails: {s}"),
            )),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Part {
    pub x: u64,
    pub m: u64,
    pub a: u64,
    pub s: u64,
}

impl Part {
    pub fn eval(&self) -> u64 {
        self.x + self.m + self.a + self.s
    }
}

impl Index<Category> for Part {
    type Output = u64;

    fn index(&self, index: Category) -> &Self::Output {
        match index {
            Category::X => &self.x,
            Category::M => &self.m,
            Category::A => &self.a,
            Category::S => &self.s,
        }
    }
}

impl IndexMut<Category> for Part {
    fn index_mut(&mut self, index: Category) -> &mut Self::Output {
        match index {
            Category::X => &mut self.x,
            Category::M => &mut self.m,
            Category::A => &mut self.a,
            Category::S => &mut self.s,
        }
    }
}

impl FromStr for Part {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let v = s
            .split(&['{', '}', ','])
            .filter(|part| !part.is_empty())
            .map(|part| {
                let tokens = part.split('=').collect::<Vec<_>>();
                tokens[1].parse::<u64>().unwrap()
            })
            .collect::<Vec<_>>();

        Ok(Part {
            x: v[0],
            m: v[1],
            a: v[2],
            s: v[3],
        })
    }
}

#[derive(Debug)]
pub struct Condition {
    pub category: Category,
    pub value: u64,
    pub ordering: Ordering,
    pub target: String,
}

impl Condition {
    fn always_hit_condition(target: &str) -> Self {
        Condition {
            category: Category::X,
            value: 0,
            ordering: Ordering::Greater,
            target: target.to_owned(),
        }
    }
}

impl FromStr for Condition {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let err = Err(Error::new(ErrorKind::InvalidInput, "Condition"));
        let mut tokens = s.split(":");
        let part1 = tokens.next().unwrap();
        let category = part1[0..1].parse::<Category>()?;
        let ordering = match &part1[1..2] {
            ">" => Ordering::Greater,
            "<" => Ordering::Less,
            _ => return err,
        };
        let value = part1[2..].parse::<u64>().unwrap();
        let target = String::from(tokens.next().unwrap());

        Ok(Condition {
            category,
            value,
            ordering,
            target,
        })
    }
}

#[derive(Debug)]
pub struct Flow {
    pub conditions: Vec<Condition>,
}

impl FromStr for Flow {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let final_target = s.split(",").last().unwrap();
        let mut conditions = s
            .split(",")
            .filter(|part| part.contains(":"))
            .map(|part| part.parse::<Condition>())
            .collect::<Result<Vec<_>, _>>()?;
        conditions.push(Condition::always_hit_condition(final_target));
        Ok(Flow { conditions })
    }
}
