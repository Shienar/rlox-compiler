use std::fs;
use std::io;
use std::io::Write;
use crate::ast::Stmt;
use crate::interpreter::Interpreter;
use crate::resolver::Resolver;
use crate::token::{Token, Scanner, TokenType, LiteralType};
use crate::parser::Parser;

pub struct LoxParseError;

#[derive(Clone)]
pub struct LoxRuntimeError {
    token: Token,
    msg: String,
}

impl LoxRuntimeError {
    pub fn new(token: Token, msg: String) -> Self {
        Self {
            token,
            msg
        }
    }

    pub fn new_msg(msg: String) -> Self {
        Self {
            token: Token::new(TokenType::EOF, "".to_string(), LiteralType::None, -1),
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

    fn get_tokens(&mut self, char_list : Vec<char>) -> Vec<Token> {
        let mut scanner : Scanner = Scanner::new(self, char_list);
        scanner.scan_tokens()
    }
    fn parse_tokens(&mut self, token_list : Vec<Token>) -> Stmt {
        let mut parser: Parser = Parser::new(self, token_list);
        let result = parser.parse();
        match result {
            Ok(stmt) => stmt,
            Err(..) => Stmt::Empty
        }
    }

    fn run(&mut self, char_list : Vec<char>, interpreter: &mut Interpreter) {
        self.had_compile_error = false;
        self.had_compile_error = false;

        let token_list = self.get_tokens(char_list);
        let statement_block = self.parse_tokens(token_list);

        let mut resolver: Resolver = Resolver::new(interpreter);
        resolver.resolve_stmt(&statement_block, self);

        if self.has_error() {
            return;
        }

        interpreter.interpret_stmt(&statement_block, self);
    }

    pub fn run_file(&mut self, path : &str) -> io::Result<()> {
        let char_list: Vec<char> = fs::read_to_string(path)?.chars().collect();
        let mut interpreter: Interpreter = Interpreter::new();
        self.run(char_list, &mut interpreter);
        Ok(())
    }

    pub fn run_prompt(&mut self) {
        let mut interpreter: Interpreter = Interpreter::new();
        loop {
            print!("> ");
            _ = io::stdout().flush();

            let mut input: String = String::new();
            match io::stdin().read_line(&mut input) {
                Ok(0) | Err(..) => break,
                Ok(..) => self.run(input.chars().collect(), &mut interpreter)
            };
        }
    }

    pub fn has_error(&self) -> bool {
        self.had_compile_error || self.had_runtime_error
    }

    pub fn error(&mut self, line: i32, message: &str) {
        self.report(line, "", message);
    }

    pub fn error_from_token(&mut self, token: Token, message: &str) {
        if token.get_kind() == TokenType::EOF {
            self.report(token.get_line(), " at end", message);
        } else {
            let location : String = " at '".to_string() + token.get_lexeme().as_str() + "'";
            self.report(token.get_line(), location.as_str(), message);
        }
    }

    pub fn runtime_error(&mut self, e: LoxRuntimeError) {
        println!("[line {}] Error: {}", e.token.get_line(), e.msg);
        self.had_runtime_error = true;
    }

    pub fn report(&mut self, line: i32, location: &str, message: &str) {
        println!("[line {line}] Error{location}: {message}");
        self.had_compile_error = true;
    }
}