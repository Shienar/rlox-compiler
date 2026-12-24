use std::{any::Any, rc::Rc, str, sync};
use core::fmt;
use std::collections;
use crate::{class::{LoxClass, LoxClassInstance}, function::LoxFunction, interpreter::Interpreter, lox::{Lox, LoxRuntimeError}};

static KEYWORDS_MAP: sync::LazyLock<collections::HashMap<&'static str, TokenType>> = sync::LazyLock::new(|| {
    collections::HashMap::from([
        ("and", TokenType::AND),
        ("class", TokenType::CLASS),
        ("else", TokenType::ELSE),
        ("false", TokenType::FALSE),
        ("for", TokenType::FOR),
        ("fun", TokenType::FUN),
        ("if", TokenType::IF),
        ("nil", TokenType::NIL),
        ("or", TokenType::OR),
        ("print", TokenType::PRINT),
        ("return", TokenType::RETURN),
        ("super", TokenType::SUPER),
        ("this", TokenType::THIS),
        ("true", TokenType::TRUE),
        ("var", TokenType::VAR),
        ("while", TokenType::WHILE),
    ])
});

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum TokenType {
    // Single-character tokens.
    LEFT_PAREN, RIGHT_PAREN, LEFT_BRACE, RIGHT_BRACE,
    COMMA, DOT, MINUS, PLUS, SEMICOLON, SLASH, STAR,

    // One or two character tokens.
    BANG, BANG_EQUAL,
    EQUAL, EQUAL_EQUAL,
    GREATER, GREATER_EQUAL,
    LESS, LESS_EQUAL,

    // Literals.
    IDENTIFIER, STRING, NUMBER,

    // Keywords.
    AND, CLASS, ELSE, FALSE, FUN, FOR, IF, NIL, OR,
    PRINT, RETURN, SUPER, THIS, TRUE, VAR, WHILE,

    EOF
}

impl fmt::Display for TokenType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

pub enum LiteralType {
    ClassInstance(LoxClassInstance),
    Callable(Rc<dyn Callable>),
    String(String),
    Number(f64),
    Bool(bool),
    Nil,
    None,
}

impl Clone for LiteralType {
    fn clone(&self) -> Self {
        match self {
            Self::ClassInstance(c) => Self::ClassInstance(c.clone()),
            Self::Callable(c) => Self::Callable(Rc::clone(c)),
            Self::String(s) => Self::String(s.clone()),
            Self::Number(n) => Self::Number(*n),
            Self::Bool(b) => Self::Bool(*b),
            Self::Nil => Self::Nil,
            Self::None => Self::None,
        }
    }
}

impl fmt::Debug for LiteralType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ClassInstance(c) => write!(f, "{c}"),
            Self::Callable(_) => write!(f, "func"),
            Self::Bool(b) => f.debug_tuple("Bool").field(b).finish(),
            Self::Number(n) => f.debug_tuple("Number").field(n).finish(),
            Self::String(s) => f.debug_tuple("String").field(s).finish(),
            Self::Nil => write!(f, "Nil"),
            Self::None => write!(f, "())"),
        }
    }
}

impl fmt::Display for LiteralType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ClassInstance(c) => write!(f, "{c}"),
            Self::Callable(_) => write!(f, "func"),
            Self::Bool(b) => write!(f, "{}", b),
            Self::Number(n) => write!(f, "{}", n),
            Self::String(s) => write!(f, "{}", s),
            Self::Nil => write!(f, "Nil"),
            Self::None => write!(f, "()")
        }

    }
}

impl PartialEq for LiteralType {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Callable(a), Self::Callable(b)) => Rc::ptr_eq(a, b),
            (Self::String(a), Self::String(b)) => a == b,
            (Self::Number(a), Self::Number(b)) => a == b,
            (Self::Bool(a), Self::Bool(b)) => a == b,
            (Self::Nil, Self::Nil) | (Self::None, Self::None) => true,
            _ => false,
        }
    }
}

pub trait Callable {
    fn as_any(&self) -> &dyn Any;
    fn as_any_rc(self: Rc<Self>) -> Rc<dyn Any>;

    fn arity(&self) -> usize;

    fn call(&self, args: &Vec<LiteralType>, interpreter: &mut Interpreter, compiler: &mut Lox) -> Result<LiteralType, LoxRuntimeError>;
}

#[derive(Debug, Clone)]
pub struct Token {
    kind: TokenType,
    lexeme: String,
    literal: LiteralType,
    line: i32,
}

impl Token {
    pub fn new(kind: TokenType, lexeme: String, literal: LiteralType, line: i32) -> Self {
        Self {
            kind,
            lexeme,
            literal,
            line
        }
    }

    pub fn get_kind(&self) -> TokenType {
        self.kind
    }

    pub fn get_lexeme(&self) -> String {
        self.lexeme.clone()
    }

    pub fn get_literal(&self) -> LiteralType {
        self.literal.clone()
    }

    pub fn get_line(&self) -> i32 {
        self.line
    }
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {} {}", self.kind, self.lexeme, self.literal)
    }
}

pub struct Scanner<'a>{
    compiler: &'a mut Lox,
    source: Vec<char>,
    tokens: Vec<Token>,
    start: usize,
    current: usize,
    line: i32,
}

impl<'a> Scanner<'a> {
    pub fn new(compiler : &'a mut Lox, source: Vec<char>) -> Self {
        Self {
            compiler,
            source,
            tokens: Vec::new(),
            start: 0,
            current: 0,
            line: 1,
        }
    }

    fn add_token(&mut self, kind: TokenType, literal: LiteralType) {
        let text : String = self.source[self.start..self.current].iter().collect();
        self.tokens.push(Token::new(kind, text, literal, self.line));
    }

    fn match_token(&mut self, expected: char) -> bool {
        if let Some(c) = self.source.get(self.current) {
            if *c != expected {
                return false;
            }
        } else {
            return false;
        }

        self.current += 1;
        return true;
    }

    fn scan_string(&mut self) {
        while let Some(c) = self.source.get(self.current) && *c != '"' {
            if *c == '\n' {
                self.line += 1;
            }

            self.current += 1;
        }

        if self.current >= self.source.len() {
            self.compiler.error(self.line, "Unterminated String");
        }

        self.start += 1;
        let substr : String = self.source[self.start..self.current].iter().collect();
        self.add_token(TokenType::STRING, LiteralType::String(substr));

        self.current += 1; // index of character after closing "
    }

    fn scan_digit(&mut self) {
        while let Some(c) = self.source.get(self.current) && *c >= '0' && *c <= '9' {
            self.current += 1;
        }

        if let Some(c1) = self.source.get(self.current)  && *c1 == '.' && let Some(c2) = self.source.get(self.current + 1) && *c2 >= '0' && *c2 <= '9'{
            self.current += 1; //Consume '.'

            while let Some(c) = self.source.get(self.current) && *c >= '0' && *c <= '9' {
                self.current += 1;
            }
        }

        let num: f64 = self.source[self.start..self.current].into_iter().collect::<String>().parse().unwrap();
        self.add_token(TokenType::NUMBER, LiteralType::Number(num));
    }

    fn scan_identifier(&mut self) {
        while let Some(c) = self.source.get(self.current) && (c.is_alphanumeric() || *c == '_') {
            self.current += 1;
        }

        let substr : String = self.source[self.start..self.current].iter().collect();
        if let Some(kind) = KEYWORDS_MAP.get(substr.as_str()) {
            self.add_token(*kind, LiteralType::None);
        } else {
            self.add_token(TokenType::IDENTIFIER, LiteralType::None);
        }
    }

    fn scan_token(&mut self) {
        if let Some(c) = self.source.get(self.current) {
            self.current += 1;
            match c {
                '(' => self.add_token(TokenType::LEFT_PAREN, LiteralType::None),
                ')' => self.add_token(TokenType::RIGHT_PAREN, LiteralType::None),
                '{' => self.add_token(TokenType::LEFT_BRACE, LiteralType::None),
                '}' => self.add_token(TokenType::RIGHT_BRACE, LiteralType::None),
                ',' => self.add_token(TokenType::COMMA, LiteralType::None),
                '.' => self.add_token(TokenType::DOT, LiteralType::None),
                '-' => self.add_token(TokenType::MINUS, LiteralType::None),
                '+' => self.add_token(TokenType::PLUS, LiteralType::None),
                ';' => self.add_token(TokenType::SEMICOLON, LiteralType::None),
                '*' => self.add_token(TokenType::STAR, LiteralType::None),
                '!' => {
                    let token : TokenType = if self.match_token('=') { TokenType::BANG_EQUAL } else { TokenType::BANG };
                    self.add_token(token, LiteralType::None);
                },
                '=' => {
                    let token : TokenType = if self.match_token('=') { TokenType::EQUAL_EQUAL } else { TokenType::EQUAL };
                    self.add_token(token, LiteralType::None);
                },
                '<' => {
                    let token : TokenType = if self.match_token('=') { TokenType::LESS_EQUAL } else { TokenType::LESS };
                    self.add_token(token, LiteralType::None);
                },
                '>' => {
                    let token : TokenType = if self.match_token('=') { TokenType::GREATER_EQUAL } else { TokenType::GREATER };
                    self.add_token(token, LiteralType::None);
                },
                '/' => {
                    if self.match_token('/') {
                        //Comments
                        while let Some(c) = self.source.get(self.current) {
                            self.current += 1;
                            match c {
                                '\n' => break,
                                _ => ()
                            }
                        }
                    } else {
                        self.add_token(TokenType::SLASH, LiteralType::None)
                    }
                }
                ' ' | '\r' | '\t' => (),
                '\n' => self.line += 1,
                '"' => self.scan_string(),
                '0'..='9' => self.scan_digit(),
                _ => {
                    if c.is_alphabetic() || *c == '_' {
                        self.scan_identifier();
                    } else {
                        self.compiler.error(self.line, "Unexpected character")
                    }
                }
            }
        }

    }

    pub fn scan_tokens(&mut self) -> Vec<Token> {
        self.tokens.clear();
        while self.current < self.source.len() {
            self.start = self.current;
            self.scan_token();
        }

        self.start = self.current;
        self.add_token(TokenType::EOF, LiteralType::None);
        self.tokens.clone()
    }
}