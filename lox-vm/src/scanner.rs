use crate::scanner::TokenType::EOF;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[allow(non_camel_case_types)]
pub enum TokenType {
    // Single-character tokens.
    LEFT_PAREN = 0, RIGHT_PAREN,
    LEFT_BRACE, RIGHT_BRACE,
    COMMA, DOT, MINUS, PLUS,
    SEMICOLON, SLASH, STAR,
    // One or two character tokens.
    BANG, BANG_EQUAL,
    EQUAL, EQUAL_EQUAL,
    GREATER, GREATER_EQUAL,
    LESS, LESS_EQUAL,
    // Literals.
    IDENTIFIER, STRING, NUMBER,
    // Keywords.
    AND, CLASS, ELSE, FALSE,
    FOR, FUN, IF, NIL, OR,
    PRINT, RETURN, SUPER, THIS,
    TRUE, VAR, WHILE,

    ERROR, EOF
}

#[derive(Clone)]
pub struct Token {
    kind: TokenType,
    lexeme: String,
    line: i32
}

impl Token {
    pub fn new(kind: TokenType, lexeme: String, line: i32) -> Self {
        Self {
            kind,
            lexeme,
            line
        }
    }

    pub fn new_blank() -> Self {
        Self {
            kind: TokenType::ERROR,
            lexeme: "<uninitialized token>".to_string(),
            line: 1,
        }
    }

    pub fn get_kind(&self) -> TokenType {
        self.kind.clone()
    }
    pub fn get_lexeme(&self) -> String {
        self.lexeme.clone()
    }
    pub fn get_line(&self) -> i32 {
        self.line.clone()
    }
}

pub struct Scanner {
    source_text: Vec<char>,
    start_index: usize,
    current_index: usize,
    line: i32,
}

impl Scanner {
    pub fn new(source_text: String) -> Self {
        Self {
            source_text: source_text.chars().collect(),
            start_index: 0,
            current_index: 0,
            line: 1
        }
    }

    pub fn reload(&mut self, source_text: String) {
        self.source_text = source_text.chars().collect();
        self.start_index = 0;
        self.current_index = 0;
        self.line = 1;
    }

    fn is_at_end(&self) -> bool {
        self.current_index >= self.source_text.len()
    }

    pub fn advance(&mut self) -> Option<char> {
        self.current_index += 1;
        self.source_text.get(self.current_index - 1).copied()
    }

    fn peek(&self) -> Option<char> {
        self.source_text.get(self.current_index).copied()
    }
    fn peek_next(&self) -> Option<char> {
        self.source_text.get(self.current_index + 1).copied()
    }

    fn match_char(&mut self, expected: char) -> bool {
        if self.is_at_end() || self.source_text[self.current_index] != expected {
            return false;
        }
        self.current_index += 1;
        true
    }

    pub fn scan_token(&mut self) -> Token {
        self.skip_whitespace();
        self.start_index = self.current_index;

        if self.is_at_end() {
            return Token::new(TokenType::EOF, "".to_string(), self.line);
        }


        if let Some(c) = self.advance() {
            match c {
                '(' => Token::new(TokenType::LEFT_PAREN, c.to_string(), self.line),
                ')' => Token::new(TokenType::RIGHT_PAREN, c.to_string(), self.line),
                '{' => Token::new(TokenType::LEFT_BRACE, c.to_string(), self.line),
                '}' => Token::new(TokenType::RIGHT_BRACE, c.to_string(), self.line),
                ';' => Token::new(TokenType::SEMICOLON, c.to_string(), self.line),
                ',' => Token::new(TokenType::COMMA, c.to_string(), self.line),
                '.' => Token::new(TokenType::DOT, c.to_string(), self.line),
                '-' => Token::new(TokenType::MINUS, c.to_string(), self.line),
                '+' => Token::new(TokenType::PLUS, c.to_string(), self.line),
                '/' => Token::new(TokenType::SLASH, c.to_string(), self.line),
                '*' => Token::new(TokenType::STAR, c.to_string(), self.line),

                '!' => Token::new(if self.match_char('=') { TokenType::BANG_EQUAL } else { TokenType::BANG }, c.to_string(), self.line),
                '=' => Token::new(if self.match_char('=') { TokenType::EQUAL_EQUAL } else { TokenType::EQUAL }, c.to_string(), self.line),
                '<' => Token::new(if self.match_char('=') { TokenType::LESS_EQUAL } else { TokenType::LESS }, c.to_string(), self.line),
                '>' => Token::new(if self.match_char('=') { TokenType::GREATER_EQUAL } else { TokenType::GREATER }, c.to_string(), self.line),

                '"' => {
                    while let Some(char) = self.peek() && char != '"' {
                        if (char == '\n') {
                            self.line += 1;
                        }
                        self.advance();
                      }

                      if (self.is_at_end()) {
                        Token::new(TokenType::ERROR, "Unterminated String.".to_string(), self.line)
                      } else {
                        // The closing quote.
                        self.advance();
                        Token::new(TokenType::STRING, String::from_iter(&self.source_text[self.start_index..self.current_index]), self.line)
                      }
                }

                '0'..='9' => {
                    while let Some(char) = self.peek() && char.is_numeric() {
                        self.advance();
                    }

                    if let Some(next) = self.peek() && next == '.' {
                        self.advance();

                        while let Some(char) = self.peek() && char.is_numeric() {
                            self.advance();
                        }
                    }

                    Token::new(TokenType::NUMBER, String::from_iter(&self.source_text[self.start_index..self.current_index]), self.line)
                }

                _ => {
                    if c.is_alphabetic() || c == '_' {
                        while let Some(next) = self.peek() && (next.is_alphanumeric() || next == '_') {
                            self.advance();
                        }

                        let kind: TokenType = match c {
                            'a' => self.check_keyword(1, "nd".to_string(), TokenType::AND),
                            'c' => self.check_keyword(1, "lass".to_string(), TokenType::CLASS),
                            'e' => self.check_keyword(1, "lse".to_string(), TokenType::ELSE),
                            'f' => {
                                if self.current_index - self.start_index > 1 {
                                    match self.source_text[self.current_index + 1] {
                                        'a' => self.check_keyword(2, "lse".to_string(), TokenType::FALSE),
                                        'o' => self.check_keyword(2, "r".to_string(), TokenType::FALSE),
                                        'u' => self.check_keyword(2, "n".to_string(), TokenType::FALSE),
                                        _ => TokenType::IDENTIFIER,
                                    }
                                } else {
                                    TokenType::IDENTIFIER
                                }
                            },
                            'i' => self.check_keyword(1, "f".to_string(), TokenType::IF),
                            'n' => self.check_keyword(1, "il".to_string(), TokenType::NIL),
                            'o' => self.check_keyword(1, "r".to_string(), TokenType::OR),
                            'p' => self.check_keyword(1, "rint".to_string(), TokenType::PRINT),
                            'r' => self.check_keyword(1, "eturn".to_string(), TokenType::RETURN),
                            't' => {
                                if self.current_index - self.start_index > 1 {
                                    match self.source_text[self.current_index + 1] {
                                        'h' => self.check_keyword(2, "is".to_string(), TokenType::THIS),
                                        'r' => self.check_keyword(2, "ue".to_string(), TokenType::TRUE),
                                        _ => TokenType::IDENTIFIER,
                                    }
                                } else {
                                    TokenType::IDENTIFIER
                                }
                            },
                            's' => self.check_keyword(1, "uper".to_string(), TokenType::SUPER),
                            'v' => self.check_keyword(1, "ar".to_string(), TokenType::VAR),
                            'w' => self.check_keyword(1, "hile".to_string(), TokenType::WHILE),
                            _ => TokenType::IDENTIFIER,
                        };
                        Token::new(kind, String::from_iter(&self.source_text[self.start_index..self.current_index]), self.line)

                    } else {
                        Token::new(TokenType::ERROR, "Unexpected  character.".to_string(), self.line)
                    }
                }
            }
        } else {
            Token::new(TokenType::ERROR, format!("Scanning past end of source. Current={},Length={}", self.current_index, self.source_text.len()), self.line)
        }

    }

    fn skip_whitespace(&mut self) {
        while let Some(c) = self.peek() {
            match c {
                ' ' => _ = self.advance(),
                '\r' => _ = self.advance(),
                '\t' => _ = self.advance(),
                '\n' => {
                    self.line += 1;
                    _ = self.advance();
                },
                '/' => {
                    if let Some(next) = self.peek_next() {
                        while let Some(comment_character) = self.peek() && comment_character != '\n' {
                            _ = self.advance();
                        }
                    }
                },
                _ => return
            };
        }
    }

    fn check_keyword(&self, start_offset: usize, rest: String, kind: TokenType) -> TokenType {
        let start: usize = self.start_index + start_offset;
        let end: usize = start + rest.len();
        if String::from_iter(&self.source_text[start..end]) == rest {
            kind
        } else {
            TokenType::IDENTIFIER
        }
    }
}