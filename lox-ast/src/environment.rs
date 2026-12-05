use std::collections::HashMap;
use crate::lox::{Lox, LoxRuntimeError};
use crate::token::{LiteralType, Token};
use std::cell::RefCell;
use std::rc::Rc;

pub struct Environment {
    enclosing_environment: Option<Rc<RefCell<Environment>>>,
    values: HashMap<String, LiteralType>,
}

impl Environment {
    pub fn new(enclosing_environment: Option<Rc<RefCell<Environment>>>) -> Rc<RefCell<Self>> {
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

    pub fn get(&self, name: &Token, compiler: &mut Lox) -> Option<LiteralType> {
        let Some(v) = self.values.get(&name.get_lexeme()) else {
            compiler.runtime_error(LoxRuntimeError::new(name.clone(), format!("Undefined variable '{}'.", name.get_lexeme())));

            if let Some(env) = &self.enclosing_environment {
                return env.borrow().get(name, compiler);
            }

            return None
        };
        Some(v.clone())
    }
}