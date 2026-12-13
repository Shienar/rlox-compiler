use crate::ast::{Expr, Stmt, ast_format_stmt_as_lisp};
use crate::environment::Environment;
use crate::token::{Token, LiteralType, TokenType};
use crate::lox::{Lox, LoxRuntimeError};
use std::rc::Rc;
use std::cell::RefCell;


pub struct Interpreter {
    environment: Rc<RefCell<Environment>>,
}

impl Interpreter {
    pub fn new() -> Self {
        Self {
            environment: Environment::new(None),
        }
    }

    pub fn interpret_expr(&mut self, expr: &Expr, compiler: &mut Lox) {
        match self.evaluate(expr, compiler) {
            Ok(literal) => println!("{}", literal),
            Err(e) => compiler.runtime_error(e)
        }
    }

    pub fn interpret_stmt(&mut self, stmt: &Stmt, compiler: &mut Lox) {
        //println!("{}", ast_format_stmt_as_lisp(stmt));

        match stmt {
            Stmt::Empty => (),
            Stmt::Expression(expr) => {
                _ = self.evaluate(expr, compiler);
            },
            Stmt::Print(expr) => {
                match self.evaluate(expr, compiler) {
                    Ok(literal) => println!("{}", literal),
                    Err(e) => compiler.runtime_error(e)
                }
            },
            Stmt::Var {name, initializer } => {
                let value: Result<LiteralType, LoxRuntimeError> = self.evaluate(initializer, compiler);
                match value {
                    Ok(literal) => self.environment.borrow_mut().define(name.get_lexeme(), literal),
                    Err(e) => compiler.runtime_error(e),
                }
            }
            Stmt::Block(stmts) => {
                let previous = Rc::clone(&self.environment);

                self.environment = Environment::new(Some(previous.clone()));
                self.interpret_stmts(stmts, compiler);

                self.environment = Rc::clone(&previous);
            }
            Stmt::If { condition, then_branch, else_branch } => {
                let value: Result<LiteralType, LoxRuntimeError> = self.evaluate(condition, compiler);
                let unpacked_value: LiteralType = match value {
                    Ok(literal) => literal,
                    Err(e) => {
                        compiler.runtime_error(e);
                        return;
                    }
                };

                if self.is_truthy(unpacked_value) {
                    self.interpret_stmt(then_branch, compiler);
                } else {
                    self.interpret_stmt(else_branch, compiler);
                }
            }
            Stmt::While { condition, body } => {
                let mut value: Result<LiteralType, LoxRuntimeError> = self.evaluate(condition, compiler);
                let mut unpacked_value: LiteralType = match value {
                    Ok(literal) => literal,
                    Err(e) => {
                        compiler.runtime_error(e);
                        return;
                    }
                };

                while self.is_truthy(unpacked_value) {
                    self.interpret_stmt(body, compiler);

                    value = self.evaluate(condition, compiler);
                    unpacked_value = match value {
                        Ok(literal) => literal,
                        Err(e) => {
                            compiler.runtime_error(e);
                            return;
                        }
                    };
                }

            }
        }
    }

    pub fn interpret_stmts(&mut self, stmts: &Vec<Stmt>, compiler: &mut Lox) {
        for stmt in stmts {
            self.interpret_stmt(stmt, compiler);
            if compiler.has_error() {
                break;
            }
        }
    }

    fn evaluate(&mut self, expr: &Expr, compiler: &mut Lox) -> Result<LiteralType, LoxRuntimeError> {
        match expr {
            Expr::Literal { value } => Ok(value.clone()),
            Expr::Grouping { expression } => self.evaluate(expression, compiler),
            Expr::Unary { operator, right } => {
                let eval_right: LiteralType = self.evaluate(right, compiler)?;

                match operator.get_kind() {
                    TokenType::BANG => Ok(LiteralType::Bool(!self.is_truthy(eval_right))),
                    TokenType::MINUS => {
                        match eval_right {
                            LiteralType::Number(n) => Ok(LiteralType::Number(-n)),
                            _ => Err(LoxRuntimeError::new(operator.clone(), String::from("Attempted negation on non-number.")))
                        }
                    }
                    _ => unreachable!("No other unary token type.")
                }
            },
            Expr::Variable { name } => {
                match self.environment.borrow().get(name, compiler) {
                    Some(v) => Ok(v.clone()),
                    None => Err(LoxRuntimeError::new(name.clone(), String::from("Variable is undefined.")))
                }
            },
            Expr::Assign { name, value } => {
                let v: LiteralType = self.evaluate(value, compiler)?;
                self.environment.borrow_mut().assign(name.clone(), v.clone(), compiler);
                Ok(v)
            }
            Expr::Binary { left, operator, right } => {
                let eval_left: LiteralType = self.evaluate(left, compiler)?;
                let eval_right: LiteralType = self.evaluate(right, compiler)?;

                match operator.get_kind() {
                    TokenType::MINUS => {
                        let num_left: f64 = self.is_number(operator, &eval_left)?;
                        let num_right: f64 = self.is_number(operator, &eval_right)?;
                        Ok(LiteralType::Number(num_left - num_right))
                    },
                    TokenType::PLUS => {
                        match (eval_left, eval_right) {
                            (LiteralType::Number(l), LiteralType::Number(r)) => Ok(LiteralType::Number(l + r)),
                            (LiteralType::String(l), LiteralType::String(r)) => Ok(LiteralType::String(format!("{}{}", l, r))),
                            _ => Err(LoxRuntimeError::new(operator.clone(), String::from("Invalid usage of +")))
                        }
                    },
                    TokenType::SLASH => {
                        let num_left: f64 = self.is_number(operator, &eval_left)?;
                        let num_right: f64 = self.is_number(operator, &eval_right)?;
                        Ok(LiteralType::Number(num_left / num_right))
                    },
                    TokenType::STAR => {
                        let num_left: f64 = self.is_number(operator, &eval_left)?;
                        let num_right: f64 = self.is_number(operator, &eval_right)?;
                        Ok(LiteralType::Number(num_left * num_right))
                    },
                    TokenType::GREATER => {
                        let num_left: f64 = self.is_number(operator, &eval_left)?;
                        let num_right: f64 = self.is_number(operator, &eval_right)?;
                        Ok(LiteralType::Bool(num_left > num_right))
                    },
                    TokenType::GREATER_EQUAL => {
                        let num_left: f64 = self.is_number(operator, &eval_left)?;
                        let num_right: f64 = self.is_number(operator, &eval_right)?;
                        Ok(LiteralType::Bool(num_left >= num_right))
                    },
                    TokenType::LESS => {
                        let num_left: f64 = self.is_number(operator, &eval_left)?;
                        let num_right: f64 = self.is_number(operator, &eval_right)?;
                        Ok(LiteralType::Bool(num_left < num_right))
                    },
                    TokenType::LESS_EQUAL => {
                        let num_left: f64 = self.is_number(operator, &eval_left)?;
                        let num_right: f64 = self.is_number(operator, &eval_right)?;
                        Ok(LiteralType::Bool(num_left <= num_right))
                    },
                    TokenType::BANG_EQUAL => Ok(LiteralType::Bool(!self.is_equal(&eval_left, &eval_right))),
                    TokenType::EQUAL => Ok(LiteralType::Bool(self.is_equal(&eval_left, &eval_right))),
                    _ => unreachable!(),
                }
            },
            Expr::Logical { left, operator, right } => {
                let left: LiteralType = self.evaluate(left, compiler)?;
                if operator.get_kind() == TokenType::OR {
                    if self.is_truthy(left.clone()) {
                        return Ok(left)
                    }
                } else {
                    if !self.is_truthy(left.clone()) {
                        return Ok(left)
                    }
                }

                self.evaluate(right, compiler)
            }

        }
    }

    fn is_number(&self, operator: &Token, val: &LiteralType) -> Result<f64, LoxRuntimeError> {
        match val {
            LiteralType::Number(n) => Ok(*n),
            _ => Err(LoxRuntimeError::new(operator.clone(), String::from("Operand is not a number.")))
        }
    }

    fn is_truthy(&self, literal: LiteralType) -> bool {
        match literal {
            LiteralType::Nil => false,
            LiteralType::Bool(b) => b,
            _ => true
        }
    }

    fn is_equal(&self, left: &LiteralType, right: &LiteralType) -> bool {
        left == right
    }
}