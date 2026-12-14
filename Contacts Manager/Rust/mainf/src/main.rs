#![allow(unused)]
use colored::Colorize;
use cratef::{contact::Contact, print, read::Read};
use std::{io::Result, process::exit};

fn main() -> Result<()> {
    let mut value0: Read = Read::new();
    let mut value1: Contact = Contact::new();
    loop {
        print::printsmenu();
        value0.cleanup();
        print!("{}", "Select an option: ".blue());
        let value2: i64 = value0.read_int();

        match value2 {
            1 => {
                value0.cleanup();
                print!("How many contacts do you want to enter: ");
                let value2 = value0.read_int();
                if value2 <= 0 {
                    exit(0);
                }
                for repeat in 1..=value2 {
                    value1.add_contact("\nEnter name: ", "Enter phone number: ");
                }
            }

            2 => {
                println!("{}", "\nCONTACTS".blue());
                value1.view_contacts();
            }

            3 => {
                value1.delete_contact();
            }

            _ => {
                exit(0);
            }
        }
        value0.cleanup();
        print!("{}", "\nWould you like you continue? (Y/N): ".blue());
        let value: String = value0.read_string().to_lowercase();
        if value != "yes" && value != "y" {
            break;
        }
    }
    Ok(())
}
