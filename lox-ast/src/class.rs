use std::any::Any;
use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;
use std::hash::Hash;
use std::rc::Rc;
use crate::function::LoxFunction;
use crate::interpreter::Interpreter;
use crate::lox::{Lox, LoxRuntimeError};
use crate::token::{Callable, LiteralType, Token, TokenType};

#[derive(Debug, Clone)]
pub struct LoxClass {
    name: String,
    superclass: Option<Rc<LoxClass>>,
    methods: Rc<RefCell<HashMap<String, LoxFunction>>>,
}

impl fmt::Display for LoxClass {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name)
    }
}

impl LoxClass {
    pub fn new(name: String, superclass: LiteralType, methods: HashMap<String, LoxFunction>) -> Self {
        let mut superclass_as_class: Option<Rc<LoxClass>> = None;
        if let LiteralType::Callable(class) = superclass {;
            if let Some(sc) = class.as_any_rc().downcast::<LoxClass>().ok() {
                superclass_as_class = Some(Rc::clone(&sc));
            }
        }

        Self {
            name,
            superclass: superclass_as_class,
            methods: Rc::new(RefCell::new(methods)),
        }
    }

    pub fn find_method(&self, name: &String) -> Option<LoxFunction> {
        if let Some(val) = self.methods.borrow().get(name){
            return Some(val.clone());
        }

        if let Some(superclass) = &self.superclass {
            return superclass.find_method(name);
        }
        None
    }
}

impl Callable for LoxClass {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_rc(self: Rc<Self>) -> Rc<dyn Any> {
        self
    }

    fn arity(&self) -> usize {
        if let Some(function) = self.find_method(&"init".to_string()) {
            return function.arity();
        }
        0
    }

    fn call(&self, args: &Vec<LiteralType>, interpreter: &mut Interpreter, compiler: &mut Lox) -> Result<LiteralType, LoxRuntimeError> {
        let instance: LoxClassInstance = LoxClassInstance::new(Rc::new(self.clone()));
        if let Some(initializer) = self.find_method(&"init".to_string()) {
            initializer.bind(&instance).call(args, interpreter, compiler);
        }
        Ok(LiteralType::ClassInstance(instance))
    }
}

#[derive(Debug, Clone)]
pub struct LoxClassInstance {
    class: Rc<LoxClass>,
    fields: Rc<RefCell<HashMap<String, LiteralType>>>
}

impl LoxClassInstance {
    pub fn new(class: Rc<LoxClass>) -> Self {
        Self {
            class,
            fields: Rc::new(RefCell::new(HashMap::new()))
        }
    }

    pub fn set(&mut self, name: &Token, value: LiteralType) {
        self.fields.borrow_mut().insert(name.get_lexeme(), value);
    }

    pub fn get(&self, name: &Token) -> Result<LiteralType, LoxRuntimeError> {
        if let Some(literal) = self.fields.borrow().get(&name.get_lexeme()) {
            Ok(literal.clone())
        } else if let Some(function) = self.class.find_method(&name.get_lexeme()) {
            Ok(LiteralType::Callable(Rc::new(function.bind(self))))
        } else {
            Err(LoxRuntimeError::new(name.clone(), format!("Undefined property {}.", name.get_lexeme())))
        }
    }
}

impl fmt::Display for LoxClassInstance {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} instance", self.class)
    }
}