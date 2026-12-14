use colored::Colorize;
use std::io::{Write, stdout};

fn clear_terminal() {
    stdout().flush().unwrap();
    print!("\x1B[3J\x1B[H\x1B[2J");
}

pub fn printsmenu() {
    clear_terminal();
    println!("{}", "\nContact Manager\n".blue());
    println!("(1) Add Contact");
    println!("(2) View contacts");
    println!("(3) Delete contact file");
    println!("(4) Exit\n");
}
