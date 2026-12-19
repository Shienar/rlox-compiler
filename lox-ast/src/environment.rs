use std::collections::HashMap;
use std::env;
use crate::lox::{Lox, LoxRuntimeError};
use crate::token::{LiteralType, Token, TokenType};
use std::cell::{Ref, RefCell};
use std::rc::Rc;

#[derive(Debug)]
pub struct Environment {
    enclosing_environment: Option<Rc<RefCell<Self>>>,
    values: HashMap<String, LiteralType>,
}

impl Environment {
    pub fn new(enclosing_environment: Option<Rc<RefCell<Self>>>) -> Rc<RefCell<Self>> {
        Rc::new(
            RefCell::new(
                Self {
                    values: HashMap::new(),
                    enclosing_environment,
                }
            )
        )
    }

    pub fn define(&mut self, name: String, value: LiteralType) {
        self.values.insert(name, value);
    }

    pub fn assign(&mut self, name: Token, value: LiteralType, compiler: &mut Lox) {
        if let Some(v) = self.values.get_mut(&name.get_lexeme()) {
            *v = value;
        } else {
            if let Some(env) = &mut self.enclosing_environment {
                env.borrow_mut().assign(name, value, compiler);
                return;
            }

            compiler.runtime_error(LoxRuntimeError::new(name.clone(), format!("Undefined variable '{}'.", name.get_lexeme())));
        }
    }

    pub fn get_token(&self, name: &Token, compiler: &mut Lox) -> Option<LiteralType> {
        let Some(v) = self.values.get(&name.get_lexeme()) else {
            if let Some(env) = &self.enclosing_environment {
                return env.borrow().get_token(name, compiler);
            }

            compiler.runtime_error(LoxRuntimeError::new(name.clone(), format!("Undefined variable '{}'.", name.get_lexeme())));
            return None
        };
        Some(v.clone())
    }

    pub fn get_name(&self, name: &String, compiler: &mut Lox) -> Option<LiteralType> {
        let Some(v) = self.values.get(name) else {
            if let Some(env) = &self.enclosing_environment {
                return env.borrow().get_name(name, compiler);
            }

            compiler.runtime_error(LoxRuntimeError::new_msg(format!("Undefined variable '{}'.", name)));
            return None
        };
        Some(v.clone())
    }

    pub fn get_at(environment: &Rc<RefCell<Self>>, distance: i32, key: String, compiler: &mut Lox) -> Option<LiteralType> {
        Environment::ancestor(environment, distance)?.borrow().get_name(&key, compiler)
    }

    pub fn assign_at(environment: &Rc<RefCell<Self>>, distance: i32, name: Token, value: LiteralType, compiler: &mut Lox) -> Result<(), LoxRuntimeError> {
        Environment::ancestor(environment, distance)
            .ok_or(LoxRuntimeError::new_msg("Failed to locate ancestor.".to_string()))?
                .borrow_mut().assign(name, value, compiler);
        Ok(())
    }

    pub fn ancestor(environment: &Rc<RefCell<Self>>, distance: i32) -> Option<Rc<RefCell<Self>>> {
        let mut env: Rc<RefCell<Self>> = Rc::clone(environment);
        for _ in 0..distance {
            let temp: Rc<RefCell<Environment>> = env.borrow().enclosing_environment.clone()?;
            env = temp;
        }
        Some(env)
    }
}