use std::collections::HashMap;

#[derive(Debug)]
pub enum Module {
    FlipFlop(bool),
    Conjunction,
    Broadcast,
}

#[derive(Debug)]
pub struct Entry {
    pub module: Module,
    pub targets: Vec<String>,
}

pub fn process_line(line: &str) -> (String, Entry) {
    let v = line.split(" -> ").collect::<Vec<_>>();
    let name = v.get(0).unwrap();
    let (name, module) = match line.chars().next().unwrap() {
        '%' => (String::from(&name[1..]), Module::FlipFlop(false)),
        '&' => (String::from(&name[1..]), Module::Conjunction),
        _ => (String::from("broadcast"), Module::Broadcast),
    };

    let targets = v.get(1).unwrap().split(", ").map(String::from).collect();
    (name, Entry { module, targets })
}

pub fn build_tables(
    contents: &str,
) -> (
    HashMap<String, Entry>,
    HashMap<String, HashMap<String, bool>>,
) {
    let _x = contents.lines().map(process_line);

    let mut map: HashMap<String, Entry> = HashMap::from_iter(_x);
    map.insert(
        String::from("rx"),
        Entry {
            module: Module::Conjunction,
            targets: vec![],
        },
    );

    let mut sources: HashMap<String, HashMap<String, bool>> = HashMap::new();
    for (name, entry) in &map {
        for target in &entry.targets {
            if let Some(Entry {
                module: Module::Conjunction,
                ..
            }) = map.get(target)
            {
                sources
                    .entry(target.clone())
                    .and_modify(|s| {
                        s.insert(name.clone(), false);
                    })
                    .or_insert_with(|| {
                        let mut m = HashMap::new();
                        m.insert(name.clone(), false);
                        m
                    });
            }
        }
    }

    (map, sources)
}
