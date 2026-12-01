use crate::token::{Token, TokenType, LiteralType};
use crate::ast::Expr;
use crate::lox;


pub struct Parser<'a> {
    compiler: &'a mut lox::Lox,
    tokens: Vec<Token>,
    current: usize,
}

impl<'a> Parser<'a> {
    pub fn new(compiler: &'a mut lox::Lox, tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            current: 0,
            compiler
        }
    }

    fn match_token_type(&mut self, token_types: &[TokenType]) -> bool {
        for token_type in token_types {
            if self.check(token_type) {
                _ = self.advance();
                return true;
            }
        }

        false
    }

    fn previous(&self) -> Option<&Token> {
        self.tokens.get(self.current - 1)
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.current)
    }

    fn check(&self, token_type: &TokenType) -> bool {
        if let Some(token) = self.tokens.get(self.current) {
            return token.get_kind() == *token_type;
        }
        false
    }

    fn advance(&mut self) -> Option<&Token> {
        self.current += 1;
        self.previous()
    }

    pub fn parse(&mut self) -> Box<Expr> {
        match self.expression() {
            Ok(expr) => expr,
            Err(..) => Box::new(Expr::Literal { value: LiteralType::None })
        }
    }

    fn expression(&mut self) -> Result<Box<Expr>, lox::LoxParseError> {
        self.equality()
    }

    fn equality(&mut self) -> Result<Box<Expr>, lox::LoxParseError> {
        let mut left: Box<Expr> = self.comparison()?;

        while self.match_token_type(&[TokenType::BANG_EQUAL, TokenType::EQUAL_EQUAL]) {
            let operator: Token = self.previous().unwrap().clone();
            let right: Box<Expr> = self.comparison()?;
            left = Box::new(Expr::Binary { left, operator, right })
        }

        Ok(left)
    }

    fn comparison(&mut self) -> Result<Box<Expr>, lox::LoxParseError> {
        let mut left: Box<Expr> = self.term()?;

        while self.match_token_type(&[TokenType::GREATER_EQUAL, TokenType::GREATER, TokenType::LESS_EQUAL, TokenType::LESS]) {
            let operator: Token = self.previous().unwrap().clone();
            let right: Box<Expr> = self.term()?;
            left = Box::new(Expr::Binary { left, operator, right })
        }

        Ok(left)
    }

    fn term(&mut self) -> Result<Box<Expr>, lox::LoxParseError> {
        let mut left: Box<Expr> = self.factor()?;

        while self.match_token_type(&[TokenType::MINUS, TokenType::PLUS]) {
            let operator: Token = self.previous().unwrap().clone();
            let right: Box<Expr> = self.factor()?;
            left = Box::new(Expr::Binary { left, operator, right })
        }

        Ok(left)
    }

    fn factor(&mut self) -> Result<Box<Expr>, lox::LoxParseError> {
        let mut left: Box<Expr> = self.unary()?;

        while self.match_token_type(&[TokenType::SLASH, TokenType::STAR]) {
            let operator: Token = self.previous().unwrap().clone();
            let right: Box<Expr> = self.unary()?;
            left = Box::new(Expr::Binary { left, operator, right })
        }

        Ok(left)
    }

    fn unary(&mut self) -> Result<Box<Expr>, lox::LoxParseError> {
        if self.match_token_type(&[TokenType::BANG, TokenType::MINUS]) {
            let operator: Token = self.previous().unwrap().clone();
            let right: Box<Expr> = self.unary()?;
            return Ok(Box::new(Expr::Unary { operator, right }));
        }

        self.primary()
    }

    fn primary(&mut self) -> Result<Box<Expr>, lox::LoxParseError> {
        if self.match_token_type(&[TokenType::FALSE]) {
            return Ok(Box::new(Expr::Literal { value: LiteralType::Bool(false) }))
        } else if self.match_token_type(&[TokenType::TRUE]) {
            return Ok(Box::new(Expr::Literal { value: LiteralType::Bool(true) }))
        } else if self.match_token_type(&[TokenType::NIL]) {
            return Ok(Box::new(Expr::Literal { value: LiteralType::Nil }))
        } else if self.match_token_type(&[TokenType::NUMBER, TokenType::STRING]) {
            return Ok(Box::new(Expr::Literal { value: self.previous().unwrap().get_literal() }))
        }

        if self.match_token_type(&[TokenType::LEFT_PAREN]) {
            let expr : Box<Expr> = self.expression()?;
            self.consume(&TokenType::RIGHT_PAREN, "Expect ')' after expression.")?;
            return Ok(Box::new(Expr::Grouping { expression: expr }));
        }
        Err(lox::LoxParseError)
    }

    fn consume(&mut self, token_type: &TokenType, msg: &str) -> Result<Option<&Token>, lox::LoxParseError> {
        if self.check(token_type) {
            return Ok(self.advance());
        }

        self.compiler.error_from_token(self.peek().unwrap().clone(), msg);
        Err(lox::LoxParseError)
    }

    fn synchronize(&mut self) {
        self.advance();

        while self.current < self.tokens.len() {
            if self.previous().unwrap().get_kind() == TokenType::SEMICOLON {
                return;
            }

            let peeked: TokenType = self.peek().unwrap().get_kind();

            match peeked {
                TokenType::CLASS |
                TokenType::FUN |
                TokenType::VAR |
                TokenType::FOR |
                TokenType::IF |
                TokenType::WHILE |
                TokenType::PRINT |
                TokenType::RETURN  => return,
                _ => ()
            };

            self.advance();
        }
    }
}