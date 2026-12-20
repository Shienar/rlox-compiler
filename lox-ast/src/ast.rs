use std::hash::{Hash, Hasher};
use crate::token::{Token, LiteralType};

#[derive(Debug, Clone)]
pub struct Expr {
    pub id: ExprID,
    pub kind: ExprType
}

impl Expr {
    pub fn new(kind: ExprType, next_id: &mut u64) -> Self {
        let ret: Self = Self {
            id: ExprID(*next_id),
            kind
        };
        *next_id += 1;
        ret
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ExprID(u64);

#[derive(Debug, Clone)]
pub enum ExprType {
    Empty,
    Binary {
        left: Box<Expr>,
        operator: Token,
        right: Box<Expr>
    },
    Call {
        callee: Box<Expr>,
        paren: Token,
        args: Vec<Box<Expr>>,
        arity: usize,
    },
    Get {
        name: Token,
        object: Box<Expr>,
    },
    Grouping {
        expression: Box<Expr>
    },
    Literal {
        value: LiteralType
    },
    Logical {
        left: Box<Expr>,
        operator: Token,
        right: Box<Expr>
    },
    Unary {
        operator: Token,
        right: Box<Expr>
    },
    Set {
        object: Box<Expr>,
        name: Token,
        value: Box<Expr>,
    },
    Super {
        keyword: Token,
        method: Token,
    },
    This {
        keyword: Token,
    },
    Variable {
        name: Token
    },
    Assign {
        name: Token,
        value: Box<Expr>,
    }
}

#[derive(Debug, Clone)]
pub enum Stmt {
    Empty,
    Expression(Box<Expr>),
    Function {
        name: Token,
        params: Vec<Token>,
        body: Box<Stmt>,
    },
    Print(Box<Expr>),
    Return {
        keyword: Token,
        value: Box<Expr>,
    },
    Var {
        name: Token,
        initializer: Box<Expr>
    },
    Block(Vec<Stmt>),
    Class {
        name: Token,
        superclass: Box<Expr>,
        methods: Vec<Stmt>
    },
    If {
        condition: Box<Expr>,
        then_branch: Box<Stmt>,
        else_branch: Box<Stmt>
    },
    While {
        condition: Box<Expr>,
        body: Box<Stmt>
    }
}

fn parenthesize(name: String, expressions: &[&Box<Expr>]) -> String {
    let mut result: String = format!("({name}");

    for expr in expressions {
        result.push(' ');
        result.push_str(&ast_format_expr_as_lisp(&expr));
    }
    result.push(')');
    result
}

/// abstract syntax tree printout
pub fn ast_format_expr_as_lisp(expr: &Expr) -> String {
    match &expr.kind {
        ExprType::Empty => "<empty>".to_string(),
        ExprType::Binary { left, operator, right} => parenthesize(operator.get_lexeme(), &[&left, &right]),
        ExprType::Grouping { expression} => parenthesize("group".to_string(), &[&expression]),
        ExprType::Call { callee, paren, args , arity} => parenthesize(ast_format_expr_as_lisp(&callee), args.iter().collect::<Vec<_>>().as_slice()),
        ExprType::Literal { value } => value.to_string(),
        ExprType::Unary { operator, right } => parenthesize(operator.get_lexeme(), &[&right]),
        ExprType::Variable { name } => name.get_lexeme(),
        ExprType::Assign { name, value } => format!("(setf {} {})", name.get_lexeme(), ast_format_expr_as_lisp(&value)),
        ExprType::Logical { left, operator, right } => parenthesize(operator.get_lexeme(), &[&left, &right]),
        _ => "<unhandled expr>".to_string(),
    }
}
pub fn ast_format_stmt_as_lisp(stmt: &Stmt) -> String {
    match stmt {
        Stmt::Empty => "()".to_string(),
        Stmt::Expression(expr) => ast_format_expr_as_lisp(expr),
        Stmt::Function { name, params, body } => {
            let mut result: String = "(defun".to_string();
            result.push_str(&name.get_lexeme());

            for i in 0..params.len() {
                result.push_str(&params[i].get_lexeme());
            }
            result.push('\n');

            result.push_str(&ast_format_stmt_as_lisp(body));

            result.push(')');

            result
        }
        Stmt::Return { keyword, value } => format!("(return-from <func> {})", ast_format_expr_as_lisp(value)),
        Stmt::Print(val) => format!("(print {})", ast_format_expr_as_lisp(val)),
        Stmt::Var { name, initializer } => format!("(setf {} {})", name.get_lexeme(), ast_format_expr_as_lisp(initializer)),
        Stmt::Block(list) => {
            let mut result: String = "(progn ".to_string();
            for stmt in list {
                result += "\n";
                result += ast_format_stmt_as_lisp(stmt).as_str();
            }
            result += ")";

            result
        }
        Stmt::If { condition, then_branch, else_branch } => format!("(if ({})\n({})\n({}))\n",
                                                                                                    ast_format_expr_as_lisp(condition),
                                                                                                    ast_format_stmt_as_lisp(then_branch),
                                                                                                    ast_format_stmt_as_lisp(else_branch)),
        Stmt::While { condition, body } => format!("(while ({})\n({}))\n",
                                                                        ast_format_expr_as_lisp(condition),
                                                                        ast_format_stmt_as_lisp(body)),
        Stmt::Class { name, superclass, methods } => format!("(defclass {} ...)", name.get_lexeme())
    }
}