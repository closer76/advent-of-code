use closer_d01 as my_lib;
use std::fs;
use std::io;

fn main() -> io::Result<()> {
    let contents = fs::read_to_string("input.txt")?
        .lines()
        .map(|s| String::from(s))
        .collect::<Vec<_>>();

    println!("{:?}", my_lib::solve(&contents));

    Ok(())
}
