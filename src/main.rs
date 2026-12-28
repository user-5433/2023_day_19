mod common;
mod part_1;
mod part_2;

fn main() {
    match part_1::sum_1() {
        Ok(result) => println!("{}", result),
        Err(e) => eprintln!("{}", e),
    }

    match part_2::sum_2() {
        Ok(result) => println!("{}", result),
        Err(e) => eprintln!("{}", e),
    }
}