use crate::scanner::{Scanner, Token, TokenType};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
#[allow(non_camel_case_types)]
pub enum Precedence {
    NONE = 0,
    ASSIGNMENT,
    OR,
    AND,
    EQUALITY,
    COMPARISON,
    TERM,
    FACTOR,
    UNARY,
    CALL,
    PRIMARY
}

pub struct Parser {
    current: Token,
    previous: Token,
    had_error: bool,
    panic_mode: bool,
}

impl Parser {
    pub fn new() -> Self {
        Self {
            current: Token::new_blank(),
            previous: Token::new_blank(),
            had_error: false,
            panic_mode: false,
        }
    }

    pub fn reset(&mut self) {
        self.current = Token::new_blank();
        self.previous = Token::new_blank();
        self.had_error = false;
        self.panic_mode = false;
    }

    pub fn had_error(&self) -> bool {
        self.had_error
    }

    pub fn get_current(&self) -> Token {
        self.current.clone()
    }
    pub fn get_previous(&self) -> Token {
        self.previous.clone()
    }

    pub fn reset_errors(&mut self) {
        self.had_error = false;
        self.panic_mode = false;
    }

    pub fn advance(&mut self, scanner: &mut Scanner) {
        self.previous = self.current.clone();

        loop {
            self.current = scanner.scan_token();

            if self.current.get_kind() != TokenType::ERROR {
                break;
            }

            self.error_at_current("Encountered ERROR Token.".to_string());
        }
    }

    pub fn consume(&mut self, kind: TokenType, msg: String, scanner: &mut Scanner) {
        if self.current.get_kind() == kind {
            self.advance(scanner);
            return;
        }

        self.error_at_current(msg);
    }

    pub fn error_at_current(&mut self, msg: String) {
        self.error_at(self.current.clone(), msg);
    }

    pub fn error_at_previous(&mut self, msg: String) {
            self.error_at(self.previous.clone(), msg);
    }

    pub fn error_at(&mut self, token: Token, msg: String) {
        if self.panic_mode {
            return;
        }

        eprint!("[line {}] Error", token.get_line());

        match token.get_kind() {
            TokenType::EOF => eprint!(" at end"),
            TokenType::ERROR => (),
            _ => eprint!(" at {}", token.get_lexeme())
        };

        eprint!(": {}", msg);
        self.had_error = true;
        self.panic_mode = true;
    }
}