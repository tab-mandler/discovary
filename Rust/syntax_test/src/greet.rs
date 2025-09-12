use std::io;

/// Prompts the user for input from standard input and returns it as a String.
///
/// # Examples
///
/// ```
/// let name = get_name();
/// ```
///
/// # Panics
///
/// This function will panic if it fails to read a line from standard input.
fn get_name() -> String {
    let mut user_input: String = String::new();
    io::stdin()
        .read_line(&mut user_input)
        .expect("Failed to read line");
    user_input
}
/// Capitalizes the first character of a string slice in place if it is ASCII.
///
/// This function operates directly on the provided mutable string reference.
/// It does nothing if the string is empty or the first character is not ASCII.
///
/// # Examples
///
/// ```
/// let mut s = String::from("hello");
/// make_ascii_titlecase(&mut s);
/// assert_eq!(s, "Hello");
///
fn make_ascii_titlecase(s: &mut str) {
    if let Some(r) = s.get_mut(0..1) {
        r.make_ascii_uppercase();
    }
}
/// A simple greeter application.
///
/// This program asks the user for their name, capitalizes the first letter,
/// and prints a personalized greeting.
fn main() {
    println!("what is your name?");
    let mut name: String = get_name();
    make_ascii_titlecase(&mut name);
    println!("Hello, {}!", name.trim());
}
