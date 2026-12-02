use closer_d02 as my_lib;
use std::fs;
use std::io;

fn main() -> io::Result<()> {
    let contents = fs::read_to_string("input.txt")?;

    println!("{:?}", my_lib::solve(&contents));

    Ok(())
}
