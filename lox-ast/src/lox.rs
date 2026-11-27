use std::fs;
use std::io;
use std::io::Write;
use crate::token;

pub struct Lox {
    has_error: bool
}

impl Lox {
    pub fn new() -> Self {
        Self {
            has_error: false
        }
    }

    fn run(&mut self, char_list : Vec<char>) {
        let mut scanner : token::Scanner = token::Scanner::new(self, char_list);
        let token_list = scanner.scan_tokens();
        for tok in token_list {
            println!("{tok}");
        }
    }

    pub fn run_file(&mut self, path : &str) -> io::Result<()> {
        let char_list: Vec<char> = fs::read_to_string(path)?.chars().collect();
        self.run(char_list);
        Ok(())
    }

    pub fn run_prompt(&mut self) {
        loop {
            print!("> ");
            _ = io::stdout().flush();

            let mut input: String = String::new();
            match io::stdin().read_line(&mut input) {
                Ok(0) | Err(..) => break,
                Ok(..) => self.run(input.chars().collect())
            };
        }
    }

    pub fn error(&mut self, line: i32, message: &str) {
        self.report(line, "", message);
    }

    pub fn report(&mut self, line: i32, location: &str, message: &str) {
        println!("[{line}] Error{location}: {message}");
        self.has_error = true;
    }
}