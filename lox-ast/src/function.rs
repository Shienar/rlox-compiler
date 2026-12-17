use crate::environment::Environment;
use crate::function;
use crate::lox::{Lox, LoxRuntimeError};
use crate::ast::Stmt;
use crate::interpreter::Interpreter;
use crate::token::{Callable, LiteralType, Token, TokenType};
use std::fmt;
use std::rc::Rc;
use std::cell::RefCell;

pub mod native_functions;

pub struct LoxFunction {
    declaration: Stmt,
    closure: Rc<RefCell<Environment>>
}

impl LoxFunction {
    pub fn new(declaration: Stmt, closure: Rc<RefCell<Environment>>) -> Self {
        Self {
            declaration,
            closure
        }
    }
}

impl Callable for LoxFunction  {
    fn arity(&self) -> usize {
        let Stmt::Function { name, params, body } = &self.declaration else {
            return 0
        };

        params.len()
    }

    fn call(&self, args: &Vec<LiteralType>, interpreter: &mut Interpreter, compiler: &mut Lox) -> Result<LiteralType, LoxRuntimeError> {
        let old_environment: Rc<RefCell<Environment>> = interpreter.get_environment();
        let function_environment: Rc<RefCell<Environment>> = Environment::new(Some(Rc::clone(&self.closure)));

        let Stmt::Function { name, params, body } = &self.declaration else {
            return Err(LoxRuntimeError::new(Token::new(TokenType::NIL, "".to_string(), LiteralType::None, -1),
                        "Attempted to call a non-function.".to_string()));
        };

        if params.len() != args.len() {
            return Err(LoxRuntimeError::new(Token::new(TokenType::NIL, "".to_string(), LiteralType::None, -1),
                        "Function arguments does not match expected parameter length.".to_string()));
        }

        for i in 0..params.len() {
            function_environment.borrow_mut().define(params[i].get_lexeme(), args[i].clone());
        }

        interpreter.set_environment(function_environment);

        let mut return_value: LiteralType = LiteralType::Nil;
        let return_result: Result<(), LiteralType> = interpreter.interpret_stmt(&body, compiler);
        match return_result {
            Ok(..) => (),
            Err(literal) => return_value = literal,
        }

        interpreter.set_environment(old_environment);
        Ok(return_value)
    }
}


impl fmt::Display for LoxFunction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Stmt::Function { name, params, body } = &self.declaration else {
            return write!(f, "<invalid fn>");
        };

        write!(f, "<fn {}>", name.get_lexeme())
    }
}