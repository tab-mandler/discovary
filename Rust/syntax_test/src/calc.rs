use core::f64;
use std::io;

/// Get user input as String.
///
/// # Examples
///
/// ```
/// let input = get_input();
/// ```
///
/// # Panics
///
/// This function will panic if it fails to read a line from standard input.
fn get_input() -> String {
    let mut user_input: String = String::new();
    io::stdin()
        .read_line(&mut user_input)
        .expect("Failed to read line");
    user_input
}
/// Ensures the input string contains only ASCII digits; otherwise panics.
fn convert_to_number(s: &str) -> f64 {
    s.parse::<f64>().expect("Failed to parse number")
}
/// ensures the input is an operator (+, -, *, /); otherwise panics.
fn unwrap_operator(s: &str) -> char {
    match s {
        "+" | "-" | "*" | "/" => s.chars().next().unwrap(),
        _ => panic!("Not an operator"),
    }
}
/// Prompts the user for a number and returns it as an f64.
fn number_input() -> f64 {
    println!("Enter a number:");
    let input: String = get_input();
    let number: f64 = convert_to_number(input.trim());
    number
}
/// Prompts the user for an operator and returns it as a char.
fn operator_input() -> char {
    println!("Enter an operator (+, -, *, /):");
    let input: String = get_input();
    unwrap_operator(input.trim());
}
/// Performs a calculation based on two f64 and an operator.
fn calculate(a: f64, b: f64, operator: char) -> f64 {
    if b == 0.0 && operator == '/' {
        panic!("Division by zero is not allowed");
    }
    match operator {
        '+' => a + b,
        '-' => a - b,
        '*' => a * b,
        '/' => a / b,
        _ => panic!("Unsupported operator"),
    }
}
fn main() {
    let a: f64 = number_input();
    let operator: char = operator_input();
    let b: f64 = number_input();

    let result: f64 = calculate(a, b, operator);
    println!("Result: {}", result);
}
