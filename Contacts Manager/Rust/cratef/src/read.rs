use std::io::{Write, stdin, stdout};
pub struct Read {
    pub string: String,
    pub float: f64,
    pub integer: i64,
}

impl Read {
    pub fn new() -> Self {
        Self {
            string: String::new(),
            float: 0.0,
            integer: 0,
        }
    }

    pub fn read_string(&mut self) -> String {
        stdout().flush().unwrap();
        stdin()
            .read_line(&mut self.string)
            .expect("Failed to read line");
        let value: &str = &self.string;
        value.trim().to_string()
    }

    pub fn read_float(&mut self) -> f64 {
        let mut string: String = String::new();
        stdout().flush().unwrap();
        stdin().read_line(&mut string).expect("Failed to read line");
        self.float = string.trim().parse().expect("Failed to read line");
        self.float
    }

    pub fn read_int(&mut self) -> i64 {
        let mut string: String = String::new();
        stdout().flush().unwrap();
        stdin().read_line(&mut string).expect("Failed to read line");
        self.integer = string.trim().parse().expect("Failed to read line");
        self.integer
    }

    pub fn cleanup(&mut self) {
        self.string.clear();
        self.integer = 0;
        self.float = 0.0;
    }
}
