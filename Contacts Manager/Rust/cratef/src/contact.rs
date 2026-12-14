use crate::read::Read;
use colored::Colorize;
use std::{
    fs::{File, OpenOptions, remove_file},
    io::{BufRead, BufReader, Write},
};

pub struct Contact {
    pub name_input: String,
    pub phone_number_input: String,
}

impl Contact {
    pub fn new() -> Self {
        Self {
            name_input: String::new(),
            phone_number_input: String::new(),
        }
    }

    pub fn add_contact(&mut self, name: &str, phone_number: &str) {
        let mut value: Read = Read::new();
        print!("{}", name);
        self.name_input = value.read_string();
        value.cleanup();
        print!("{}", phone_number);
        self.phone_number_input = value.read_string();
        value.cleanup();

        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open("../contacts.txt");
        writeln!(
            file.expect("Failed to open file"),
            "\nName: {}\nPhone Number: {}",
            self.name_input,
            self.phone_number_input
        )
        .unwrap();
    }

    pub fn view_contacts(&mut self) {
        let file = File::open("../contacts.txt").expect("Faiked to open");
        let reader = BufReader::new(file);

        for line in reader.lines() {
            let line = line.expect("Failed to read line");
            println!("{}", line);
        }
    }

    pub fn delete_contact(&mut self) {
        let mut value: Read = Read::new();
        value.cleanup();
        print!("{}", "\nAre you sure you want to delete? (Y/N): ".blue());
        let value1 = value.read_string().to_lowercase();
        if value1 == "yes" || value1 == "y" {
            remove_file("../contacts.txt").expect("Failed to remove file");
            println!("File deleted");
        }
    }
}
