mod day_01;
mod day_02;
mod hello;

use std::io;

fn main() {
    let mut input = String::new();
    println!("Input the day you would like to run");
    match io::stdin().read_line(&mut input) {
        Ok(_) => match input.trim() {
            "1" => day_01::execute_base(),
            "2" => day_02::execute_base(),
            other => println!("Unknown day: {other}"),
        },
        Err(error) => println!("error: {error}"),
    }
}
