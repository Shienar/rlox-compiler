use crate::class::LoxClassInstance;
use crate::environment::Environment;
use crate::function;
use crate::lox::{Lox, LoxRuntimeError};
use crate::ast::Stmt;
use crate::interpreter::Interpreter;
use crate::token::{Callable, LiteralType, Token, TokenType};
use std::any::Any;
use std::fmt;
use std::rc::Rc;
use std::cell::RefCell;

pub mod native_functions;

#[derive(Debug, Clone)]
pub struct LoxFunction {
    declaration: Stmt,
    closure: Rc<RefCell<Environment>>,
    is_initializer: bool,
}

impl LoxFunction {
    pub fn new(declaration: Stmt, closure: Rc<RefCell<Environment>>, is_initializer: bool) -> Self {
        Self {
            declaration,
            closure,
            is_initializer,
        }
    }

    pub fn bind(&self, instance: &LoxClassInstance) -> Self {
        let env: Rc<RefCell<Environment>> = Environment::new(Some(self.closure.clone()));
        env.borrow_mut().define("this".to_string(), LiteralType::ClassInstance(instance.clone()));
        LoxFunction::new(self.declaration.clone(), env, self.is_initializer)
    }
}

impl Callable for LoxFunction  {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_rc(self: Rc<Self>) -> Rc<dyn Any> {
        self
    }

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
            return Err(LoxRuntimeError::new_msg("Attempted to call a non-function.".to_string()));
        };

        if params.len() != args.len() {
            return Err(LoxRuntimeError::new_msg("Function arguments does not match expected parameter length.".to_string()));
        }

        for i in 0..params.len() {
            function_environment.borrow_mut().define(params[i].get_lexeme(), args[i].clone());
        }

        interpreter.set_environment(function_environment);

        let return_result: Result<(), LiteralType> = interpreter.interpret_stmt(&body, compiler);

        let return_value: Result<LiteralType, LoxRuntimeError> = if self.is_initializer {
            Environment::get_at(&self.closure, 0, "this".to_string(), compiler).
                ok_or(LoxRuntimeError::new_msg("Cannot find 'this' in class initializer scope.".to_string()))
        } else  {
            match return_result {
                Ok(..) => Ok(LiteralType::Nil),
                Err(literal) => Ok(literal),
            }
        };

        interpreter.set_environment(old_environment);
        return_value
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