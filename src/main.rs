#![allow(unused)]

use std::{ io, print };

fn main() {
    println!("Convert Celsius to Fahrenheit");
    println!("Enter 1 for Celsius to Fahrenheit");
    println!("Enter 2 for Fahrenheit to Celsius");

    let mut choice = String::new();

    io::stdin().read_line(&mut choice).expect("Failed to read input");

    if choice.trim() == "1" {
        println!("Enter your input to convert to Fahrenheit");
        let mut input = String::new();

        io::stdin().read_line(&mut input).expect("Failed to read input");
        let celsius = input.trim().parse::<f64>().expect("Please enter a valid number");

        let result = celsius * 1.8 + 32.0;

        println!("The result is: {}", result);
    } else if choice.trim() == "2" {
        println!("Enter your input to convert to Celsius");
        let mut input = String::new();

        io::stdin().read_line(&mut input).expect("Failed to read input");
        let fahrenheit = input.trim().parse::<f64>().expect("Please enter a valid number");
        let result = (fahrenheit - 32.0) / 1.8;

        println!("The result is: {}", result);
    } else {
        println!("Invalid choice. Please enter 1 or 2.");
    }
}
