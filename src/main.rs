use std::io;

fn main() {
    println!(
        "=============================================\n Welcome to the Counter Program \n============================================="
    );
    counter()
}

fn counter() {
    println!("Starting the counter from 0");
    let mut number: i64 = 0;

    println!("Type 1. to increment the count");
    println!("Type 2. to decrement the count");
    println!("Type 3. to quit the program");
    println!("Type 0. to reset the count.");

    loop {
        println!("Counter : {}", number);
        let mut input = String::new();

        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input");

        let parsed_input: i64 = match input.trim().parse() {
            Ok(number) => number,
            Err(_) => {
                println!("Enter valid input");
                continue;
            }
        };

        match parsed_input {
            1 => increment(&mut number),
            2 => decrement(&mut number),
            0 => reset(&mut number),
            3 => {
                println!("Quitting Counter at {}", number);
                println!("To Use Counter progarm again type cargo run");
                break;
            }
            _ => println!("Unknown input,Please enter correct input"),
        }
    }
}

fn increment(number: &mut i64) {
    *number += 1;
    println!("Incremented by 1.");
}

fn decrement(number: &mut i64) {
    *number -= 1;
    println!("Decremented by 1.");
}

fn reset(number: &mut i64) {
    *number = 0;
    println!("Count is set to 0");
}
