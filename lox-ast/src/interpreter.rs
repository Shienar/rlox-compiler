use crate::ast::Expr;
use crate::token::{Token, LiteralType, TokenType};
use crate::lox;

pub fn interpret(expr: &Expr, compiler: &mut lox::Lox) {
    match evaluate(expr) {
        Ok(literal) => println!("{}", literal),
        Err(e) => compiler.runtime_error(e)
    }
}

fn evaluate(expr: &Expr) -> Result<LiteralType, lox::LoxRuntimeError> {
    match expr {
        Expr::Literal { value } => Ok(value.clone()),
        Expr::Grouping { expression } => evaluate(expression),
        Expr::Unary { operator, right } => {
            let eval_right: LiteralType = evaluate(right)?;

            match operator.get_kind() {
                TokenType::BANG => Ok(LiteralType::Bool(!is_truthy(eval_right))),
                TokenType::MINUS => {
                    match eval_right {
                        LiteralType::Number(n) => Ok(LiteralType::Number(-n)),
                        _ => Err(lox::LoxRuntimeError::new(operator.clone(), String::from("Attempted negation on non-number.")))
                    }
                }
                _ => unreachable!("No other unary token type.")
            }
        },
        Expr::Binary { left, operator, right } => {
            let eval_left: LiteralType = evaluate(left)?;
            let eval_right: LiteralType = evaluate(right)?;

            match operator.get_kind() {
                TokenType::MINUS => {
                    let num_left: f64 = is_number(operator, &eval_left)?;
                    let num_right: f64 = is_number(operator, &eval_right)?;
                    Ok(LiteralType::Number(num_left - num_right))
                },
                TokenType::PLUS => {
                    match (eval_left, eval_right) {
                        (LiteralType::Number(l), LiteralType::Number(r)) => Ok(LiteralType::Number(l + r)),
                        (LiteralType::String(l), LiteralType::String(r)) => Ok(LiteralType::String(format!("{}{}", l, r))),
                        _ => Err(lox::LoxRuntimeError::new(operator.clone(), String::from("Invalid usage of +")))
                    }
                },
                TokenType::SLASH => {
                    let num_left: f64 = is_number(operator, &eval_left)?;
                    let num_right: f64 = is_number(operator, &eval_right)?;
                    Ok(LiteralType::Number(num_left / num_right))
                },
                TokenType::STAR => {
                    let num_left: f64 = is_number(operator, &eval_left)?;
                    let num_right: f64 = is_number(operator, &eval_right)?;
                    Ok(LiteralType::Number(num_left * num_right))
                },
                TokenType::GREATER => {
                    let num_left: f64 = is_number(operator, &eval_left)?;
                    let num_right: f64 = is_number(operator, &eval_right)?;
                    Ok(LiteralType::Bool(num_left > num_right))
                },
                TokenType::GREATER_EQUAL => {
                    let num_left: f64 = is_number(operator, &eval_left)?;
                    let num_right: f64 = is_number(operator, &eval_right)?;
                    Ok(LiteralType::Bool(num_left >= num_right))
                },
                TokenType::LESS => {
                    let num_left: f64 = is_number(operator, &eval_left)?;
                    let num_right: f64 = is_number(operator, &eval_right)?;
                    Ok(LiteralType::Bool(num_left < num_right))
                },
                TokenType::LESS_EQUAL => {
                    let num_left: f64 = is_number(operator, &eval_left)?;
                    let num_right: f64 = is_number(operator, &eval_right)?;
                    Ok(LiteralType::Bool(num_left <= num_right))
                },
                TokenType::BANG_EQUAL => Ok(LiteralType::Bool(!is_equal(&eval_left, &eval_right))),
                TokenType::EQUAL => Ok(LiteralType::Bool(is_equal(&eval_left, &eval_right))),
                _ => unreachable!(),
            }
        },

    }
}

fn is_number(operator: &Token, val: &LiteralType) -> Result<f64, lox::LoxRuntimeError> {
    match val {
        LiteralType::Number(n) => Ok(*n),
        _ => Err(lox::LoxRuntimeError::new(operator.clone(), String::from("Operand is not a number.")))
    }
}

fn is_truthy(literal: LiteralType) -> bool {
    match literal {
        LiteralType::Nil => false,
        LiteralType::Bool(b) => b,
        _ => true
    }
}

fn is_equal(left: &LiteralType, right: &LiteralType) -> bool {
    left == right
}