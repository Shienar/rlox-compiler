use crate::ast::{Expr, ExprType, ExprID, Stmt, ast_format_stmt_as_lisp};
use crate::environment::Environment;
use crate::token::{Callable, LiteralType, Token, TokenType};
use crate::lox::{Lox, LoxRuntimeError};
use crate::function::{LoxFunction, native_functions::*};
use crate::class::{LoxClass, LoxClassInstance};
use std::collections::HashMap;
use std::rc::Rc;
use std::cell::RefCell;

thread_local! {
    static GLOBAL_ENVIRONMENT: Rc<RefCell<Environment>> = {
        let global: Rc<RefCell<Environment>> = Environment::new(None);
        {
            let mut global_mut = global.borrow_mut();

            global_mut.define("clock".to_string(), LiteralType::Callable(Rc::new(NativeClock)));

        }
        global
    }
}

thread_local! {
    static LOCAL_VARIABLES: RefCell<HashMap<ExprID, i32>> = RefCell::new(HashMap::new());
}

pub struct Interpreter {
    environment: Rc<RefCell<Environment>>,
}

impl Interpreter {
    pub fn new() -> Self {
        Self {
            environment: GLOBAL_ENVIRONMENT.with(Rc::clone),
        }
    }

    pub fn set_environment(&mut self, other: Rc<RefCell<Environment>>) {
        self.environment = Rc::clone(&other);
    }

    pub fn get_environment(&self) -> Rc<RefCell<Environment>> {
        Rc::clone(&self.environment)
    }

    pub fn interpret_expr(&mut self, expr: &Expr, compiler: &mut Lox) {
        match self.evaluate(expr, compiler) {
            Ok(literal) => println!("{}", literal),
            Err(e) => compiler.runtime_error(e)
        }
    }

    pub fn interpret_stmt(&mut self, stmt: &Stmt, compiler: &mut Lox) -> Result<(), LiteralType> {
        //println!("{}", ast_format_stmt_as_lisp(stmt));

        match stmt {
            Stmt::Empty => (),
            Stmt::Expression(expr) => {
                _ = self.evaluate(expr, compiler);
            },
            Stmt::Function { name, params, body } => {
                let function: Rc<LoxFunction> = Rc::new(LoxFunction::new(stmt.clone(), self.environment.clone(), false));
                self.environment.borrow_mut().define(name.get_lexeme(), LiteralType::Callable(function));
            },
            Stmt::Class { name, superclass, methods } => {
                let mut superclass_evaluated: LiteralType = LiteralType::Nil;
                if let ExprType::Variable { name: superclass_name } = &superclass.kind {
                    match self.evaluate(superclass, compiler) {
                        Ok(literal) => superclass_evaluated = literal,
                        Err(e) => compiler.runtime_error(e)
                    }

                    let LiteralType::Callable(..) = superclass_evaluated else {
                        compiler.runtime_error(LoxRuntimeError::new(name.clone(), "Superclass must be a class.".to_string()));
                        return (Ok(()));
                    };
                }

                self.environment.borrow_mut().define(name.get_lexeme(), LiteralType::Nil);

                if superclass_evaluated != LiteralType::Nil {
                    self.environment = Environment::new(Some(self.environment.clone()));
                    self.environment.borrow_mut().define("super".to_string(), superclass_evaluated.clone());
                }

                let mut mapped_methods: HashMap<String, LoxFunction> = HashMap::new();
                for method in methods {
                    if let Stmt::Function { name, params, body } = method {
                        mapped_methods.insert(
                            name.get_lexeme(),
                            LoxFunction::new(method.clone(), Rc::clone(&self.environment), name.get_lexeme().eq(&"init".to_string()))
                        );
                    }
                }

                let lox_class: LoxClass = LoxClass::new(name.get_lexeme(), superclass_evaluated.clone(), mapped_methods);

                if superclass_evaluated != LiteralType::Nil {
                    self.set_environment(Environment::ancestor(&self.environment, 1).unwrap());
                }
                self.environment.borrow_mut().assign(name.clone(), LiteralType::Callable(Rc::new(lox_class)), compiler);
            }
            Stmt::Print(expr) => {
                match self.evaluate(expr, compiler) {
                    Ok(literal) => println!("{}", literal),
                    Err(e) => compiler.runtime_error(e)
                }
            }
            Stmt::Return { keyword, value } => {
                let mut return_value: LiteralType = LiteralType::Nil;
                if !matches!(value.kind, ExprType::Empty) {
                    let result: Result<LiteralType, LoxRuntimeError> = self.evaluate(value, compiler);
                    match result {
                        Ok(literal) => return_value = literal,
                        Err(..) => ()
                    }

                    return Err(return_value);
                }
            }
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
                self.interpret_stmts(stmts, compiler)?;

                self.environment = Rc::clone(&previous);
            }
            Stmt::If { condition, then_branch, else_branch } => {
                let value: Result<LiteralType, LoxRuntimeError> = self.evaluate(condition, compiler);
                let unpacked_value: LiteralType = match value {
                    Ok(literal) => literal,
                    Err(e) => {
                        compiler.runtime_error(e);
                        return Ok(());
                    }
                };

                if self.is_truthy(unpacked_value) {
                    self.interpret_stmt(then_branch, compiler)?;
                } else {
                    self.interpret_stmt(else_branch, compiler)?;
                }
            }
            Stmt::While { condition, body } => {
                let mut value: Result<LiteralType, LoxRuntimeError> = self.evaluate(condition, compiler);
                let mut unpacked_value: LiteralType = match value {
                    Ok(literal) => literal,
                    Err(e) => {
                        compiler.runtime_error(e);
                        return Ok(());
                    }
                };

                while self.is_truthy(unpacked_value) {
                    self.interpret_stmt(body, compiler)?;

                    value = self.evaluate(condition, compiler);
                    unpacked_value = match value {
                        Ok(literal) => literal,
                        Err(e) => {
                            compiler.runtime_error(e);
                            return Ok(());
                        }
                    };
                }

            }
        }

        Ok(())
    }

    pub fn interpret_stmts(&mut self, stmts: &Vec<Stmt>, compiler: &mut Lox) -> Result<(), LiteralType> {
        for stmt in stmts {
            self.interpret_stmt(stmt, compiler)?;
            if compiler.has_error() {
                break;
            }
        }
        Ok(())
    }

    fn evaluate(&mut self, expr: &Expr, compiler: &mut Lox) -> Result<LiteralType, LoxRuntimeError> {
        match &expr.kind {
            ExprType::Empty => Ok(LiteralType::None),
            ExprType::Literal { value } => Ok(value.clone()),
            ExprType::Grouping { expression } => self.evaluate(expression, compiler),
            ExprType::Call { callee, paren, args, arity } => {
                let result: LiteralType = self.evaluate(callee, compiler)?;
                let callable = match result {
                    LiteralType::Callable(callable) => callable,
                    _ => {return Err(LoxRuntimeError::new(
                            paren.clone(),
                            "Can only call functions.".to_string(),
                        ));
                    }
                };

                let mut args_evaluated: Vec<LiteralType> = Vec::new();
                for arg in args {
                    args_evaluated.push(self.evaluate(arg, compiler)?);
                }

                if args_evaluated.len() != callable.arity() {
                    return Err(LoxRuntimeError::new(paren.clone(),
                        format!("Expected {arity} parameters, received {}", args_evaluated.len())));
                }

                callable.call(&args_evaluated, self, compiler)
            }
            ExprType::Get { name, object } => {
                let result: LiteralType = self.evaluate(object, compiler)?;
                if let LiteralType::ClassInstance(instance) = result {
                    return instance.get(name);
                }

                Err(LoxRuntimeError::new(name.clone(), "Only instances have properties.".to_string()))
            }
            ExprType::This { keyword } => {
                self.look_up_variable(keyword, expr, compiler)
            }
            ExprType::Super { keyword, method } => {
                let Some(distance) = LOCAL_VARIABLES.with_borrow(|map| map.get(&expr.id).copied()) else {
                    return Err(LoxRuntimeError::new(keyword.clone(), "Cannot find superclass.".to_string()));
                };

                let superclass: LiteralType = Environment::get_at(&self.environment, distance, "super".to_string(), compiler)
                                                .ok_or(LoxRuntimeError::new(keyword.clone(), "Cannot locate 'super' class.".to_string()))?;

                let instance_literal: LiteralType = Environment::get_at(&self.environment, distance - 1, "this".to_string(), compiler)
                                                .ok_or(LoxRuntimeError::new(keyword.clone(), "Cannot locate 'this' class.".to_string()))?;
                let LiteralType::ClassInstance(instance) = instance_literal else {
                    return Err(LoxRuntimeError::new(keyword.clone(), "Cannot extract 'this' class.".to_string()));
                };

                let method_option: Option<LoxFunction> = if let LiteralType::Callable(callable_superclass_any) = superclass {
                    let callable_superclass_option = callable_superclass_any.as_any_rc().downcast::<LoxClass>().ok();
                    if let Some(callable_superclass) = callable_superclass_option {
                        callable_superclass.find_method(&method.get_lexeme())
                    } else {
                        None
                    }
                } else {
                    None
                };
                let Some(method) = method_option else {
                    return Err(LoxRuntimeError::new(keyword.clone(), format!("Undefined superclass method {}.", method.get_lexeme())));
                };



                Ok(LiteralType::Callable(Rc::new(method.bind(&instance))))
            }
            ExprType::Unary { operator, right } => {
                let eval_right: LiteralType = self.evaluate(right, compiler)?;

                match operator.get_kind() {
                    TokenType::BANG => Ok(LiteralType::Bool(!self.is_truthy(eval_right))),
                    TokenType::MINUS => {
                        match eval_right {
                            LiteralType::Number(n) => Ok(LiteralType::Number(-n)),
                            _ => Err(LoxRuntimeError::new(operator.clone(), "Attempted negation on non-number.".to_string()))
                        }
                    }
                    _ => unreachable!("No other unary token type.")
                }
            },
            ExprType::Variable { name } => {
                self.look_up_variable(name, expr, compiler)
            },
            ExprType::Assign { name, value } => {
                let v: LiteralType = self.evaluate(value, compiler)?;

                if let Some(distance) = LOCAL_VARIABLES.with_borrow(|map| map.get(&expr.id).copied()) {
                    Environment::assign_at(&self.environment, distance, name.clone(), v.clone(), compiler);
                } else {
                    GLOBAL_ENVIRONMENT.with(Rc::clone).borrow_mut().assign(name.clone(), v.clone(), compiler);
                }

                Ok(v)
            }
            ExprType::Set { object, name, value } => {
                let mut obj: LiteralType = self.evaluate(object, compiler)?;

                if let LiteralType::ClassInstance(instance) = &mut obj {
                    let v: LiteralType = self.evaluate(value, compiler)?;
                    instance.set(name, v.clone());
                    return Ok(v);
                }

                Err(LoxRuntimeError::new(name.clone(), "Only instances have fields.".to_string()))
            }
            ExprType::Binary { left, operator, right } => {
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
                            _ => Err(LoxRuntimeError::new(operator.clone(), "Invalid usage of +".to_string()))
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
            ExprType::Logical { left, operator, right } => {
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

    pub fn resolve(&self, expr: &Expr, depth: usize) {
        LOCAL_VARIABLES.with_borrow_mut(|map| map.insert(expr.id, depth as i32));
    }

    fn look_up_variable(&self, name: &Token, expr: &Expr, compiler: &mut Lox) -> Result<LiteralType, LoxRuntimeError> {
        if let Some(distance) = LOCAL_VARIABLES.with_borrow(|map| map.get(&expr.id).copied()) {
            Environment::get_at(&self.environment, distance, name.get_lexeme(), compiler).ok_or(LoxRuntimeError::new(name.clone(), "Failed to locate variable.".to_string()))
        } else {
            GLOBAL_ENVIRONMENT.with(Rc::clone).borrow().get_token(name, compiler).ok_or(LoxRuntimeError::new(name.clone(), "Failed to find variable definition.".to_string()))
        }
    }

    fn is_number(&self, operator: &Token, val: &LiteralType) -> Result<f64, LoxRuntimeError> {
        match val {
            LiteralType::Number(n) => Ok(*n),
            _ => Err(LoxRuntimeError::new(operator.clone(), "Operand is not a number.".to_string()))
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