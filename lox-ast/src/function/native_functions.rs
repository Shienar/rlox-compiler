use std::any::Any;
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};
use crate::interpreter::Interpreter;
use crate::token::{LiteralType, Callable};
use crate::lox::{Lox, LoxRuntimeError};

pub struct NativeClock;
impl Callable for NativeClock {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_rc(self: Rc<Self>) -> Rc<dyn Any> {
        self
    }

    fn arity(&self) -> usize {
        0
    }

    fn call(&self, args: &Vec<crate::token::LiteralType>, interpreter: &mut Interpreter, compiler: &mut Lox) -> Result<LiteralType, LoxRuntimeError> {
        let seconds: f64 = SystemTime::now().duration_since(UNIX_EPOCH).expect("Failed to get system time").as_secs_f64();
        Ok(LiteralType::Number(seconds))
    }
}