use crate::token;

#[derive(Debug)]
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
    }

}

fn parenthesize(name: String, expressions: &[&Box<Expr>]) -> String {
    let mut result: String = format!("({name}");

    for expr in expressions {
        result.push(' ');
        result.push_str(&ast_format_as_lisp(&expr));
    }
    result.push(')');
    result
}

/// abstract syntax tree printout
pub fn ast_format_as_lisp(expr: &Expr) -> String {
    match expr {
        Expr::Binary { left, operator, right} => parenthesize(operator.get_lexeme(), &[left, right]),
        Expr::Grouping { expression} => parenthesize(String::from("group"), &[expression]),
        Expr::Literal { value } => value.to_string(),
        Expr::Unary { operator, right } => parenthesize(operator.get_lexeme(), &[right]),
    }
}