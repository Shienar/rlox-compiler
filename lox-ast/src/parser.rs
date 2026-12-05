use crate::token::{Token, TokenType, LiteralType};
use crate::ast::{Expr, Stmt};
use crate::lox::{Lox, LoxParseError};


pub struct Parser<'a> {
    compiler: &'a mut Lox,
    tokens: Vec<Token>,
    current: usize,
}

impl<'a> Parser<'a> {
    pub fn new(compiler: &'a mut Lox, tokens: Vec<Token>) -> Self {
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

    pub fn parse(&mut self) -> Result<Vec<Stmt>, LoxParseError> {
        let mut statements: Vec<Stmt> = Vec::new();
        while !self.check(&TokenType::EOF) {
            let stmts = self.declaration()?;
            for s in stmts {
                statements.push(s);
            }
        }

        Ok(statements)
    }

    fn declaration(&mut self) -> Result<Vec<Stmt>, LoxParseError> {
        if self.match_token_type(&[TokenType::VAR]) {
            return self.var_statement();
        }
        let result = self.statement();
        match result {
            Ok(stmt) => Ok(stmt),
            Err(e) => {
                self.synchronize();
                Err(e)
            },
        }
    }

    fn var_statement(&mut self) -> Result<Vec<Stmt>, LoxParseError> {
        let name_option: Token = self.consume(&TokenType::IDENTIFIER, "Expected a variable name")?
                                    .ok_or(LoxParseError)?
                                    .clone();

        let mut var: Box<Expr> = Box::new(Expr::Literal { value: LiteralType::Nil });
        if self.match_token_type(&[TokenType::EQUAL]) {
            var = self.expression()?;
        }

        self.consume(&TokenType::SEMICOLON, "Expected ';' after variable declaration.")?;
        Ok(vec![Stmt::Var { name: name_option, initializer: var }])
    }

    fn statement(&mut self) -> Result<Vec<Stmt>, LoxParseError> {
        if self.match_token_type(&[TokenType::PRINT]) {
            self.print_statement()
        } else if self.match_token_type(&[TokenType::LEFT_BRACE]) {
            self.block_statement()
        } else {
            self.expression_statement()
        }
    }

    fn print_statement(&mut self) -> Result<Vec<Stmt>, LoxParseError> {
        let value: Box<Expr> = self.expression()?;
        self.consume(&TokenType::SEMICOLON, "Expected a ';' after value.")?;
        Ok(vec![Stmt::Print(value)])
    }

    fn block_statement(&mut self) -> Result<Vec<Stmt>, LoxParseError> {
        let mut statements: Vec<Stmt> = Vec::new();
        while !self.check(&TokenType::RIGHT_BRACE) && !self.check(&TokenType::EOF) {
            let stmts = self.declaration()?;
            for s in stmts {
                statements.push(s);
            }
        }

        self.consume(&TokenType::RIGHT_BRACE, "Expect '}' after block.")?;
        Ok(statements)
    }

    fn expression_statement(&mut self) -> Result<Vec<Stmt>, LoxParseError> {
        let value: Box<Expr> = self.expression()?;
        self.consume(&TokenType::SEMICOLON, "Expected a ';' after expression.")?;
        Ok(vec![Stmt::Expression(value)])
    }

    fn expression(&mut self) -> Result<Box<Expr>, LoxParseError> {
        self.assignment()
    }

    fn assignment(&mut self) -> Result<Box<Expr>, LoxParseError> {
        let expr: Box<Expr> = self.equality()?;
        if self.match_token_type(&[TokenType::EQUAL]) {
            let value: Box<Expr> = self.assignment()?;
            match &*value {
                Expr::Variable { name } => return Ok(Box::new(Expr::Assign { name: name.clone(), value })),
                _ => (),
            }

            let equals: &Token = self.previous().ok_or(LoxParseError)?;
            self.compiler.error_from_token(equals.clone(), "Invalid assignment target.");
            return Err(LoxParseError);
        }

        Ok(expr)
    }

    fn equality(&mut self) -> Result<Box<Expr>, LoxParseError> {
        let mut left: Box<Expr> = self.comparison()?;

        while self.match_token_type(&[TokenType::BANG_EQUAL, TokenType::EQUAL_EQUAL]) {
            let operator: Token = self.previous().unwrap().clone();
            let right: Box<Expr> = self.comparison()?;
            left = Box::new(Expr::Binary { left, operator, right })
        }

        Ok(left)
    }

    fn comparison(&mut self) -> Result<Box<Expr>, LoxParseError> {
        let mut left: Box<Expr> = self.term()?;

        while self.match_token_type(&[TokenType::GREATER_EQUAL, TokenType::GREATER, TokenType::LESS_EQUAL, TokenType::LESS]) {
            let operator: Token = self.previous().unwrap().clone();
            let right: Box<Expr> = self.term()?;
            left = Box::new(Expr::Binary { left, operator, right })
        }

        Ok(left)
    }

    fn term(&mut self) -> Result<Box<Expr>, LoxParseError> {
        let mut left: Box<Expr> = self.factor()?;

        while self.match_token_type(&[TokenType::MINUS, TokenType::PLUS]) {
            let operator: Token = self.previous().unwrap().clone();
            let right: Box<Expr> = self.factor()?;
            left = Box::new(Expr::Binary { left, operator, right })
        }

        Ok(left)
    }

    fn factor(&mut self) -> Result<Box<Expr>, LoxParseError> {
        let mut left: Box<Expr> = self.unary()?;

        while self.match_token_type(&[TokenType::SLASH, TokenType::STAR]) {
            let operator: Token = self.previous().unwrap().clone();
            let right: Box<Expr> = self.unary()?;
            left = Box::new(Expr::Binary { left, operator, right })
        }

        Ok(left)
    }

    fn unary(&mut self) -> Result<Box<Expr>, LoxParseError> {
        if self.match_token_type(&[TokenType::BANG, TokenType::MINUS]) {
            let operator: Token = self.previous().unwrap().clone();
            let right: Box<Expr> = self.unary()?;
            return Ok(Box::new(Expr::Unary { operator, right }));
        }

        self.primary()
    }

    fn primary(&mut self) -> Result<Box<Expr>, LoxParseError> {
        if self.match_token_type(&[TokenType::FALSE]) {
            return Ok(Box::new(Expr::Literal { value: LiteralType::Bool(false) }))
        } else if self.match_token_type(&[TokenType::TRUE]) {
            return Ok(Box::new(Expr::Literal { value: LiteralType::Bool(true) }))
        } else if self.match_token_type(&[TokenType::NIL]) {
            return Ok(Box::new(Expr::Literal { value: LiteralType::Nil }))
        } else if self.match_token_type(&[TokenType::NUMBER, TokenType::STRING]) {
            return Ok(Box::new(Expr::Literal { value: self.previous().unwrap().get_literal() }))
        }

        if self.match_token_type(&[TokenType::IDENTIFIER]) {
            return Ok(Box::new(Expr::Variable { name: self.previous().unwrap().clone() }))
        }

        if self.match_token_type(&[TokenType::LEFT_PAREN]) {
            let expr : Box<Expr> = self.expression()?;
            self.consume(&TokenType::RIGHT_PAREN, "Expect ')' after expression.")?;
            return Ok(Box::new(Expr::Grouping { expression: expr }));
        }
        Err(LoxParseError)
    }

    fn consume(&mut self, token_type: &TokenType, msg: &str) -> Result<Option<&Token>, LoxParseError> {
        if self.check(token_type) {
            return Ok(self.advance());
        }

        self.compiler.error_from_token(self.peek().unwrap().clone(), msg);
        Err(LoxParseError)
    }

    fn synchronize(&mut self) {
        self.advance();

        while !self.check(&TokenType::EOF) {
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