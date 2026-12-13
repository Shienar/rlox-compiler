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
    Logical {
        left: Box<Expr>,
        operator: token::Token,
        right: Box<Expr>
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
    Empty,
    Expression(Box<Expr>),
    Print(Box<Expr>),
    Var {
        name: token::Token,
        initializer: Box<Expr>
    },
    Block(Vec<Stmt>),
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
    match expr {
        Expr::Binary { left, operator, right} => parenthesize(operator.get_lexeme(), &[left, right]),
        Expr::Grouping { expression} => parenthesize(String::from("group"), &[expression]),
        Expr::Literal { value } => value.to_string(),
        Expr::Unary { operator, right } => parenthesize(operator.get_lexeme(), &[right]),
        Expr::Variable { name } => name.get_lexeme(),
        Expr::Assign { name, value } => format!("(setf {} {})", name.get_lexeme(), ast_format_expr_as_lisp(value)),
        Expr::Logical { left, operator, right } => parenthesize(operator.get_lexeme(), &[left, right])
    }
}
pub fn ast_format_stmt_as_lisp(stmt: &Stmt) -> String {
    match stmt {
        Stmt::Empty => String::from("()"),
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
        Stmt::If { condition, then_branch, else_branch } => format!("(if ({})\n({})\n({}))\n",
                                                                                                    ast_format_expr_as_lisp(condition),
                                                                                                    ast_format_stmt_as_lisp(then_branch),
                                                                                                    ast_format_stmt_as_lisp(else_branch)),
        Stmt::While { condition, body } => format!("(while ({})\n({}))\n",
                                                                        ast_format_expr_as_lisp(condition),
                                                                        ast_format_stmt_as_lisp(body)),
    }
}