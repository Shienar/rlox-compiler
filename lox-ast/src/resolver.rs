use std::collections::HashMap;
use crate::ast::{Expr, ExprType, Stmt};
use crate::function::LoxFunction;
use crate::interpreter::Interpreter;
use crate::lox::Lox;
use crate::token::{LiteralType, Token};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FunctionType {
    NONE,
    FUNCTION,
    INITIALIZER,
    METHOD,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ClassType {
    NONE,
    CLASS,
    SUBCLASS,
}

pub struct Resolver<'a> {
    interpreter: &'a mut Interpreter,
    scopes: Vec<HashMap<String, bool>>,
    current_function: FunctionType,
    current_class: ClassType,
}

impl<'a> Resolver<'a> {

    pub fn new(interpreter: &'a mut Interpreter) -> Self {
        Self {
            interpreter,
            scopes: Vec::new(),
            current_function: FunctionType::NONE,
            current_class: ClassType::NONE,
        }
    }

    pub fn resolve_stmt(&mut self, stmt: &Stmt, compiler: &mut Lox) {
        match stmt {
            Stmt::Block(stmts) => {
                self.begin_scope();
                for s in stmts {
                    self.resolve_stmt(s, compiler);
                }
                self.end_scope();
            }
            Stmt::Var { name, initializer } => {
                self.declare(name, compiler);
                if !matches!(initializer.kind, ExprType::Literal { value: LiteralType::Nil }) {
                    self.resolve_expr(initializer, compiler);
                }
                self.define(name);
            }
            Stmt::Function { name, params, body } => {
                self.declare(name, compiler);
                self.define(name);

                self.resolve_function(stmt, FunctionType::FUNCTION, compiler);
            }
            Stmt::Expression(expr) => {
                self.resolve_expr(expr, compiler);
            }
            Stmt::If { condition, then_branch, else_branch } => {
                self.resolve_expr(condition, compiler);
                self.resolve_stmt(then_branch, compiler);
                self.resolve_stmt(else_branch, compiler); // Can be empty, which gets a () match arm.
            }
            Stmt::Print(expr) => {
                self.resolve_expr(expr, compiler);
            }
            Stmt::Return { keyword, value } => {
                if self.current_function == FunctionType::NONE {
                    compiler.error_from_token(keyword.clone(), "Cannot return from top-level code.");
                    return;
                }

                if !matches!(value.kind, ExprType::Literal { value: LiteralType::Nil }) {
                    if self.current_function == FunctionType::INITIALIZER {
                        compiler.error_from_token(keyword.clone(), "Cannot return a value from initializer.");
                        return;
                    }
                    self.resolve_expr(value, compiler);
                }
            }
            Stmt::While { condition, body } => {
                self.resolve_expr(condition, compiler);
                self.resolve_stmt(body, compiler);
            }
            Stmt::Class { name, superclass, methods } => {
                let enclosing_class: ClassType = self.current_class;
                self.current_class = ClassType::CLASS;

                self.declare(name, compiler);
                self.define(name);

                if let ExprType::Variable { name: superclass_name } = &superclass.kind {
                    if name.get_lexeme().eq(&superclass_name.get_lexeme()) {
                        compiler.error_from_token(superclass_name.clone(), "A class cannot inherit from itself.");
                        return;
                    }

                    self.current_class = ClassType::SUBCLASS;
                    self.resolve_expr(&superclass, compiler);

                    self.begin_scope();
                    self.scopes.last_mut().
                        expect("Vector is empty after pushing to vector.").
                            insert("super".to_string(), true);
                }

                self.begin_scope();
                self.scopes.last_mut().
                    expect("Vector is empty after pushing to vector.").
                        insert("this".to_string(), true);

                for method in methods {
                    if let Stmt::Function { name: method_name, params, body } = method {
                        let kind: FunctionType = if method_name.get_lexeme().eq(&"init".to_string()) {
                            FunctionType::INITIALIZER
                        } else {
                            FunctionType::METHOD
                        };

                        self.resolve_function(method, kind, compiler);
                    }
                }

                self.end_scope();
                if let ExprType::Variable { name: superclass_name } = &superclass.kind {
                    self.end_scope();
                }

                self.current_class = enclosing_class;
            }
            _ => ()
        }
    }

    fn resolve_function(&mut self, stmt: &Stmt, kind: FunctionType, compiler: &mut Lox) {
        let Stmt::Function { name, params, body } = stmt else {
            unreachable!();
        };

        let enclosing_function: FunctionType = self.current_function;
        self.current_function = kind;

        self.begin_scope();
        for param in params {
            self.declare(param, compiler);
            self.define(param);
        }
        self.resolve_stmt(body, compiler);
        self.end_scope();

        self.current_function = enclosing_function;
    }

    fn resolve_expr(&mut self, expr: &Expr, compiler: &mut Lox) {
        match &expr.kind {
            ExprType::Variable { name } => {
                if let Some(scope) = self.scopes.last_mut() && let Some(existing) = scope.get(&name.get_lexeme()) && *existing == false {
                    compiler.error_from_token(name.clone(), "Can't read local variable in its own initializer.");
                    return;
                }

                self.resolve_local(expr, name);
            }
            ExprType::Assign { name, value } => {
                self.resolve_expr(value, compiler);
                self.resolve_local(expr, name);
            }
            ExprType::Set { object, name, value } => {
                self.resolve_expr(object, compiler);
                self.resolve_expr(value, compiler);
            }
            ExprType::Super { keyword, method } => {
                if self.current_class == ClassType::NONE {
                    compiler.error_from_token(keyword.clone(), "Cannot use 'super' outside of a class.");
                } else if self.current_class == ClassType::NONE {
                    compiler.error_from_token(keyword.clone(), "Cannot use 'super' in a non-inheriting class.");
                }

                self.resolve_local(expr, keyword);
            }
            ExprType::This { keyword } => {
                if self.current_class == ClassType::NONE {
                    compiler.error_from_token(keyword.clone(), "Attempted to use 'this' outside of a class.");
                    return;
                }

                self.resolve_local(expr, keyword);
            }
            ExprType::Binary { left, operator, right } => {
                self.resolve_expr(left, compiler);
                self.resolve_expr(right, compiler);
            }
            ExprType::Call { callee, paren, args, arity } => {
                self.resolve_expr(callee, compiler);
                for arg in args {
                    self.resolve_expr(arg, compiler);
                }
            }
            ExprType::Get { name, object } => {
                self.resolve_expr(object, compiler);
            }
            ExprType::Grouping { expression } => {
                self.resolve_expr(expression, compiler);
            }
            ExprType::Logical { left, operator, right } => {
                self.resolve_expr(left, compiler);
                self.resolve_expr(right, compiler);
            }
            ExprType::Unary { operator, right } => {
                self.resolve_expr(right, compiler);
            }
            ExprType::Literal { value } => (),
            ExprType::Empty => (),
        }
    }

    fn resolve_local(&self, expr: &Expr, token: &Token) {
        for (index, scope) in self.scopes.iter().enumerate().rev() {
            if let Some(value) = scope.get(&token.get_lexeme()) {
                self.interpreter.resolve(expr, self.scopes.len() - 1 - index);
                return;
            }
        }
    }

    fn declare(&mut self, token: &Token, compiler: &mut Lox) {
        if let Some(scope) = self.scopes.last_mut() {
            if scope.contains_key(&token.get_lexeme()) {
                compiler.error_from_token(token.clone(), "Already a variable with this name in this scope.");
                return;
            }
            scope.insert(token.get_lexeme(), false);
        }
    }

    fn define(&mut self, token: &Token) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(token.get_lexeme(), true);
        }
    }

    fn begin_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    fn end_scope(&mut self) {
        self.scopes.pop();
    }
}