use crate::token;

#[derive(Debug, Clone)]
pub enum Expr {
    Binary {
        left: Box<Expr>,
        operator: token::Token,
        right: Box<Expr>
    },
    Grouping {
        expression: Box<Expr>
    },
    Literal {
        value: token::LiteralType
    },
    Unary {
        operator: token::Token,
        right: Box<Expr>
    },
    Variable {
        name: token::Token
    },
    Assign {
        name: token::Token,
        value: Box<Expr>,
    }
}

#[derive(Debug, Clone)]
pub enum Stmt {
    Expression(Box<Expr>),
    Print(Box<Expr>),
    Var {
        name: token::Token,
        initializer: Box<Expr>
    },
    Block(Vec<Stmt>)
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
    match expr {
        Expr::Binary { left, operator, right} => parenthesize(operator.get_lexeme(), &[left, right]),
        Expr::Grouping { expression} => parenthesize(String::from("group"), &[expression]),
        Expr::Literal { value } => value.to_string(),
        Expr::Unary { operator, right } => parenthesize(operator.get_lexeme(), &[right]),
        Expr::Variable { name } => name.get_lexeme(),
        Expr::Assign { name, value } => format!("(setf {} {})", name.get_lexeme(), ast_format_expr_as_lisp(value)),
    }
}
pub fn ast_format_stmt_as_lisp(stmt: &Stmt) -> String {
    match stmt {
        Stmt::Expression(expr) => ast_format_expr_as_lisp(expr),
        Stmt::Print(val) => format!("(print {})", ast_format_expr_as_lisp(val)),
        Stmt::Var { name, initializer } => format!("(setf {} {})", name.get_lexeme(), ast_format_expr_as_lisp(initializer)),
        Stmt::Block(list) => {
            let mut result: String = String::from("(progn ");
            for stmt in list {
                result += "\n";
                result += ast_format_stmt_as_lisp(stmt).as_str();
            }
            result += ")";

            result
        }
    }
}