use std::fs;
use std::io;
use std::io::Write;
use crate::ast;
use crate::interpreter::Interpreter;
use crate::token;
use crate::parser::Parser;

pub struct LoxParseError;

#[derive(Clone)]
pub struct LoxRuntimeError {
    token: token::Token,
    msg: String,
}

impl LoxRuntimeError {
    pub fn new(token: token::Token, msg: String) -> Self {
        Self {
            token,
            msg
        }
    }
}

pub struct Lox {
    had_compile_error: bool,
    had_runtime_error: bool
}

impl Lox {
    pub fn new() -> Self {
        Self {
            had_compile_error: false,
            had_runtime_error: false,
        }
    }

    fn get_tokens(&mut self, char_list : Vec<char>) -> Vec<token::Token> {
        let mut scanner : token::Scanner = token::Scanner::new(self, char_list);
        scanner.scan_tokens()
    }
    fn parse_tokens(&mut self, token_list : Vec<token::Token>) -> Vec<ast::Stmt> {
        let mut parser: Parser = Parser::new(self, token_list);
        let result = parser.parse();
        match result {
            Ok(stmts) => stmts,
            Err(..) => Vec::new() //had_compile_error gets set, we don't have to handle the error
        }
    }

    fn run(&mut self, char_list : Vec<char>) {
        self.had_compile_error = false;
        self.had_compile_error = false;

        let token_list = self.get_tokens(char_list);
        let statement_list = self.parse_tokens(token_list);

        let mut interpreter: Interpreter = Interpreter::new();
        if self.had_compile_error == false {
            interpreter.interpret_stmts(&statement_list, self);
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

    pub fn has_error(&self) -> bool {
        self.had_compile_error || self.had_runtime_error
    }

    pub fn error(&mut self, line: i32, message: &str) {
        self.report(line, "", message);
    }

    pub fn error_from_token(&mut self, token: token::Token, message: &str) {
        if token.get_kind() == token::TokenType::EOF {
            self.report(token.get_line(), " at end", message);
        } else {
            let location : String = String::from("at {") + token.get_lexeme().as_str() + String::from("'").as_str();
            self.report(token.get_line(), location.as_str(), message);
        }
    }

    pub fn runtime_error(&mut self, e: LoxRuntimeError) {
        println!("{}\n[line {}]", e.msg, e.token.get_line());
        self.had_runtime_error = true;
    }

    pub fn report(&mut self, line: i32, location: &str, message: &str) {
        println!("[{line}] Error{location}: {message}");
        self.had_compile_error = true;
    }
}