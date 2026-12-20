use crate::token::{Token, TokenType, LiteralType};
use crate::ast::{Expr, ExprID, ExprType, Stmt, ast_format_expr_as_lisp};
use crate::lox::{Lox, LoxParseError};


pub struct Parser<'a> {
    compiler: &'a mut Lox,
    tokens: Vec<Token>,
    current: usize,
    next_id: u64,
}

// General
impl<'a> Parser<'a> {
    pub fn new(compiler: &'a mut Lox, tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            current: 0,
            compiler,
            next_id: 0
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

    fn consume(&mut self, token_type: &TokenType, msg: &str) -> Result<Option<&Token>, LoxParseError> {
        if self.check(token_type) {
            return Ok(self.advance());
        }

        self.compiler.error_from_token(self.peek().unwrap().clone(), msg);
        Err(LoxParseError)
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

// Expressions
impl<'a> Parser<'a> {
    fn expression(&mut self) -> Result<Box<Expr>, LoxParseError> {
        self.assignment()
    }

    fn assignment(&mut self) -> Result<Box<Expr>, LoxParseError> {
        let expr: Box<Expr> = self.or()?;
        if self.match_token_type(&[TokenType::EQUAL]) {
            let equals: Token = self.previous().ok_or(LoxParseError)?.clone();
            let value: Box<Expr> = self.assignment()?;

            if let ExprType::Variable { name } = expr.kind {
                return Ok(
                    Box::new(
                        Expr::new(
                            ExprType::Assign { name, value },
                            &mut self.next_id)));
            } else if let ExprType::Get { name, object } = expr.kind {
                return Ok(
                    Box::new(
                        Expr::new(
                            ExprType::Set { object, name, value },
                            &mut self.next_id)));
            }

            self.compiler.error_from_token(equals.clone(), "Invalid assignment target.");
            return Err(LoxParseError);
        }

        Ok(expr)
    }

    fn or(&mut self) -> Result<Box<Expr>, LoxParseError> {
        let mut left: Box<Expr> = self.and()?;
        while self.match_token_type(&[TokenType::OR]) {
            let operator: Token = self.previous().unwrap().clone();
            let right: Box<Expr> = self.and()?;
            left = Box::new(
                Expr::new(
                    ExprType::Logical { left, operator, right },
                    &mut self.next_id));
        }
        Ok(left)
    }

    fn and(&mut self) -> Result<Box<Expr>, LoxParseError> {
        let mut left: Box<Expr> = self.equality()?;
        while self.match_token_type(&[TokenType::AND]) {
            let operator: Token = self.previous().unwrap().clone();
            let right: Box<Expr> = self.equality()?;
            left = Box::new(
                Expr::new(
                    ExprType::Logical { left, operator, right },
                    &mut self.next_id));
        }
        Ok(left)
    }

    fn equality(&mut self) -> Result<Box<Expr>, LoxParseError> {
        let mut left: Box<Expr> = self.comparison()?;

        while self.match_token_type(&[TokenType::BANG_EQUAL, TokenType::EQUAL_EQUAL]) {
            let operator: Token = self.previous().unwrap().clone();
            let right: Box<Expr> = self.comparison()?;
            left = Box::new(
                Expr::new(
                    ExprType::Binary { left, operator, right },
                    &mut self.next_id));
        }

        Ok(left)
    }

    fn comparison(&mut self) -> Result<Box<Expr>, LoxParseError> {
        let mut left: Box<Expr> = self.term()?;

        while self.match_token_type(&[TokenType::GREATER_EQUAL, TokenType::GREATER, TokenType::LESS_EQUAL, TokenType::LESS]) {
            let operator: Token = self.previous().unwrap().clone();
            let right: Box<Expr> = self.term()?;
            left = Box::new(
                Expr::new(
                    ExprType::Binary { left, operator, right },
                    &mut self.next_id));
        }

        Ok(left)
    }

    fn term(&mut self) -> Result<Box<Expr>, LoxParseError> {
        let mut left: Box<Expr> = self.factor()?;

        while self.match_token_type(&[TokenType::MINUS, TokenType::PLUS]) {
            let operator: Token = self.previous().unwrap().clone();
            let right: Box<Expr> = self.factor()?;
            left = Box::new(
                Expr::new(
                    ExprType::Binary { left, operator, right },
                    &mut self.next_id));
        }

        Ok(left)
    }

    fn factor(&mut self) -> Result<Box<Expr>, LoxParseError> {
        let mut left: Box<Expr> = self.unary()?;

        while self.match_token_type(&[TokenType::SLASH, TokenType::STAR]) {
            let operator: Token = self.previous().unwrap().clone();
            let right: Box<Expr> = self.unary()?;
            left = Box::new(
                Expr::new(
                    ExprType::Binary { left, operator, right },
                    &mut self.next_id));
        }

        Ok(left)
    }

    fn unary(&mut self) -> Result<Box<Expr>, LoxParseError> {
        if self.match_token_type(&[TokenType::BANG, TokenType::MINUS]) {
            let operator: Token = self.previous().unwrap().clone();
            let right: Box<Expr> = self.unary()?;
            return Ok(
                Box::new(
                    Expr::new(
                        ExprType::Unary { operator, right },
                        &mut self.next_id)));
        }

        self.call()
    }

    fn call(&mut self) -> Result<Box<Expr>, LoxParseError> {
        let mut expr: Box<Expr> = self.primary()?;

        loop {
            if self.match_token_type(&[TokenType::LEFT_PAREN]) {
                expr = self.finish_call(expr)?;
            } else if self.match_token_type(&[TokenType::DOT]) {
                let name: Token = self.consume(&TokenType::IDENTIFIER, "Expected property name after '.'.")?.
                                        ok_or(LoxParseError)?
                                            .clone();
                expr = Box::new(
                            Expr::new(
                                ExprType::Get { name, object: expr },
                                &mut self.next_id))
            } else {
                break;
            }
        }

        Ok(expr)
    }

    fn finish_call(&mut self, callee: Box<Expr>) -> Result<Box<Expr>, LoxParseError> {
        let mut args: Vec<Box<Expr>> = Vec::new();

        let mut paren: Token;
        if !self.match_token_type(&[TokenType::RIGHT_PAREN]) {
            loop {
                args.push(self.expression()?);

                if args.len() > 255 {
                    self.compiler.error_from_token(self.peek().ok_or(LoxParseError)?.clone(), "Functions cannot have more than 255 arguments.");
                }

                if !self.match_token_type(&[TokenType::COMMA]) {
                    break;
                }
            }

            paren = self.consume(&TokenType::RIGHT_PAREN, "Expected ')' after function arguments")?
                                    .ok_or(LoxParseError)?
                                        .clone();
        } else {
            paren = self.previous().ok_or(LoxParseError)?.clone();
        }

        let arity: usize = args.len();
        Ok(
            Box::new(
                Expr::new(
                    ExprType::Call { callee, paren, args, arity },
                    &mut self.next_id)))
    }

    fn primary(&mut self) -> Result<Box<Expr>, LoxParseError> {
        if self.match_token_type(&[TokenType::FALSE]) {
            return Ok(
                Box::new(
                    Expr::new(
                        ExprType::Literal { value: LiteralType::Bool(false) },
                        &mut self.next_id)));
        } else if self.match_token_type(&[TokenType::TRUE]) {
            return Ok(
                Box::new(
                    Expr::new(
                        ExprType::Literal { value: LiteralType::Bool(true) },
                        &mut self.next_id)));
        } else if self.match_token_type(&[TokenType::NIL]) {
            return Ok(
                Box::new(
                    Expr::new(
                        ExprType::Literal { value: LiteralType::Nil },
                        &mut self.next_id)));
        } else if self.match_token_type(&[TokenType::NUMBER, TokenType::STRING]) {
            return Ok(
                Box::new(
                    Expr::new(
                        ExprType::Literal { value: self.previous().unwrap().get_literal() },
                        &mut self.next_id)));
        } else if self.match_token_type(&[TokenType::SUPER]) {
            let keyword: Token  = self.previous().unwrap().clone();
            self.consume(&TokenType::DOT, "Expected '.' after 'super'.")?;
            let method: Token = self.consume(&TokenType::IDENTIFIER, "Expect superclass method name.")?.ok_or(LoxParseError)?.clone();
            return Ok(
                Box::new(
                    Expr::new(
                        ExprType::Super { keyword, method },
                        &mut self.next_id)));
        } else if self.match_token_type(&[TokenType::THIS]) {
            return Ok(
                Box::new(
                    Expr::new(
                        ExprType::This { keyword: self.previous().unwrap().clone() },
                        &mut self.next_id)));
        } else if self.match_token_type(&[TokenType::IDENTIFIER]) {
            return Ok(
                Box::new(
                    Expr::new(
                        ExprType::Variable { name: self.previous().unwrap().clone() },
                        &mut self.next_id)));
        } else if self.match_token_type(&[TokenType::LEFT_PAREN]) {
            let expr : Box<Expr> = self.expression()?;
            self.consume(&TokenType::RIGHT_PAREN, "Expect ')' after expression.")?;
            return Ok(
                Box::new(
                    Expr::new(
                        ExprType::Grouping { expression: expr },
                        &mut self.next_id)));
        }
        Err(LoxParseError)
    }
}

// Statements
impl<'a> Parser<'a> {
    pub fn parse(&mut self) -> Result<Stmt, LoxParseError> {
        let mut statements: Vec<Stmt> = Vec::new();
        while !self.check(&TokenType::EOF) {
            statements.push(self.declaration()?);
        }

        Ok(Stmt::Block(statements))
    }

    fn declaration(&mut self) -> Result<Stmt, LoxParseError> {
        if self.match_token_type(&[TokenType::CLASS]) {
            return self.class_declaration();
        } else if self.match_token_type(&[TokenType::FUN]) {
            return self.function_declaration("function".to_string());
        } else if self.match_token_type(&[TokenType::VAR]) {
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

    fn class_declaration(&mut self) -> Result<Stmt, LoxParseError> {
        let name: Token = self.consume(&TokenType::IDENTIFIER, &format!("Expected a class name"))?
                            .ok_or(LoxParseError)?
                            .clone();

        let mut superclass: Box<Expr> = Box::new(Expr::new(ExprType::Empty, &mut self.next_id));
        if self.match_token_type(&[TokenType::LESS]) {
            self.consume(&TokenType::IDENTIFIER, &format!("Expected a superclass name"))?;
            superclass = Box::new(
                Expr::new(
                    ExprType::Variable { name: self.previous().ok_or(LoxParseError)?.clone() },
                    &mut self.next_id));
        }

        self.consume(&TokenType::LEFT_BRACE, "Expected a '{' before class body")?;
        let mut methods: Vec<Stmt> = Vec::new();
        while !self.check(&TokenType::RIGHT_BRACE) {
            methods.push(self.function_declaration("method".to_string())?);
        }

        self.consume(&TokenType::RIGHT_BRACE, "Expected a '}' after class body")?;

        Ok(Stmt::Class { name, superclass, methods })
    }

    fn function_declaration(&mut self, kind: String) -> Result<Stmt, LoxParseError> {
        let name: Token = self.consume(&TokenType::IDENTIFIER, &format!("Expected a {kind} name"))?
                                    .ok_or(LoxParseError)?
                                    .clone();
        self.consume(&TokenType::LEFT_PAREN, &format!("Expected a '(' after {kind} name"))?;

        let mut params: Vec<Token> = Vec::new();
        if !self.check(&TokenType::RIGHT_PAREN) {
            loop {
                if params.len() >= 255 {
                    self.compiler.error_from_token(self.peek().ok_or(LoxParseError)?.clone(), &format!("{} parameter count cannot exceed 255", kind));
                }

                params.push(self.consume(&TokenType::IDENTIFIER, &format!("Expected parameter name"))?
                            .ok_or(LoxParseError)?
                            .clone());

                if !self.match_token_type(&[TokenType::COMMA]) {
                    break;
                }
            }
        }

        self.consume(&TokenType::RIGHT_PAREN, &format!("Expected a ')' after {kind}'s parameters"))?;
        self.consume(&TokenType::LEFT_BRACE, &format!("Expected a '{{' before {kind}'s body"))?;
        let body: Box<Stmt> = Box::new(self.block_statement()?);
        Ok(Stmt::Function { name, params, body })

    }

    fn var_statement(&mut self) -> Result<Stmt, LoxParseError> {
        let name: Token = self.consume(&TokenType::IDENTIFIER, "Expected a variable name")?
                                    .ok_or(LoxParseError)?
                                    .clone();

        let mut var: Box<Expr> = Box::new(
            Expr::new(
                ExprType::Literal { value: LiteralType::Nil },
                &mut self.next_id));
        if self.match_token_type(&[TokenType::EQUAL]) {
            var = self.expression()?;
        }

        self.consume(&TokenType::SEMICOLON, "Expected ';' after variable declaration.")?;
        Ok(Stmt::Var { name, initializer: var })
    }

    fn statement(&mut self) -> Result<Stmt, LoxParseError> {
        if self.match_token_type(&[TokenType::FOR]) {
            self.for_statement()
        } else if self.match_token_type(&[TokenType::WHILE]) {
            self.while_statement()
        } else if self.match_token_type(&[TokenType::RETURN]) {
            self.return_statement()
        } else if self.match_token_type(&[TokenType::IF]) {
            self.if_statement()
        } else if self.match_token_type(&[TokenType::PRINT]) {
            self.print_statement()
        } else if self.match_token_type(&[TokenType::LEFT_BRACE]) {
            self.block_statement()
        } else {
            self.expression_statement()
        }
    }

    fn for_statement(&mut self) -> Result<Stmt, LoxParseError> {
        self.consume(&TokenType::LEFT_PAREN, "Expected an opening '(' after 'for'")?;

        let mut initializer: Option<Stmt> = None;
        if self.match_token_type(&[TokenType::SEMICOLON]) {
            // initializer = None
        } else if self.match_token_type(&[TokenType::VAR]) {
            initializer = Some(self.var_statement()?);
        } else {
            initializer = Some(self.expression_statement()?);
        }

        let mut condition: Option<Box<Expr>> = Some(
            Box::new(
                Expr::new(
                    ExprType::Literal { value: LiteralType::Bool(true) },
                    &mut self.next_id)));
        if !self.check(&TokenType::SEMICOLON) {
            condition = Some(self.expression()?);
        }
        self.consume(&TokenType::SEMICOLON, "Expected ';' after loop condition.")?;

        let mut increment: Option<Box<Expr>> = None;
        if !self.check(&TokenType::RIGHT_PAREN) {
            increment = Some(self.expression()?);
        }
        self.consume(&TokenType::RIGHT_PAREN, "Expected ')' after 'for' clauses.")?;

        let mut body: Vec<Stmt> = vec![self.statement()?];

        if let Some(increment_expr) = increment {
            body.push(Stmt::Expression(increment_expr));
            body = vec![Stmt::Block(body)];
        }

        if let Some(condition_expr) = condition {
            body = vec![Stmt::While { condition: condition_expr, body: Box::new(body.get(0).unwrap().clone()) }];
        }

        if let Some(initializer_stmt) = initializer {
            body.insert(0, initializer_stmt);
            body = vec![Stmt::Block(body)];
        }

        Ok(body.get(0).unwrap().clone())
    }

    fn while_statement(&mut self) -> Result<Stmt, LoxParseError> {
        self.consume(&TokenType::LEFT_PAREN, "Expected an opening '(' after 'while'")?;
        let condition: Box<Expr> = self.expression()?;
        self.consume(&TokenType::RIGHT_PAREN, "Expected a closing ')' after 'while' expression")?;

        let body: Box<Stmt> = Box::new(self.statement()?);
        Ok(Stmt::While { condition, body })
    }

    fn return_statement(&mut self) -> Result<Stmt, LoxParseError> {
        let keyword: Token = self.previous().ok_or(LoxParseError)?.clone();

        let mut value: Box<Expr> = Box::new(Expr::new(ExprType::Empty, &mut self.next_id));
        if !self.check(&TokenType::SEMICOLON) {
            value = self.expression()?;
        }

        self.consume(&TokenType::SEMICOLON,  "Expect ';' after return value.")?;
        Ok(Stmt::Return { keyword, value })
    }

    fn if_statement(&mut self) -> Result<Stmt, LoxParseError> {
        self.consume(&TokenType::LEFT_PAREN, "Expected an opening '(' after 'if'")?;
        let condition: Box<Expr> = self.expression()?;
        self.consume(&TokenType::RIGHT_PAREN, "Expected a closing ')' after 'if' expression")?;

        let then_branch:Box<Stmt> = Box::new(self.statement()?);
        let mut else_branch: Box<Stmt> = Box::new(Stmt::Empty);

        if self.match_token_type(&[TokenType::ELSE]) {
            else_branch = Box::new(self.statement()?);
        }
        Ok(Stmt::If { condition, then_branch, else_branch })
    }

    fn print_statement(&mut self) -> Result<Stmt, LoxParseError> {
        let value: Box<Expr> = self.expression()?;
        self.consume(&TokenType::SEMICOLON, "Expected a ';' after value.")?;
        Ok(Stmt::Print(value))
    }

    fn block_statement(&mut self) -> Result<Stmt, LoxParseError> {
        let mut statements: Vec<Stmt> = Vec::new();
        while !self.check(&TokenType::RIGHT_BRACE) && !self.check(&TokenType::EOF) {
            statements.push(self.declaration()?);
        }

        self.consume(&TokenType::RIGHT_BRACE, "Expect '}' after block.")?;
        Ok(Stmt::Block(statements))
    }

    fn expression_statement(&mut self) -> Result<Stmt, LoxParseError> {
        let value: Box<Expr> = self.expression()?;
        self.consume(&TokenType::SEMICOLON, "Expected a ';' after expression.")?;
        Ok(Stmt::Expression(value))
    }
}

