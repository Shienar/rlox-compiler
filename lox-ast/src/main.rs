use std::env;
use std::process;

mod lox;
mod token;
mod ast;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() > 2 {
        println!("Error!");
        println!("Usage:");
        println!("\tcargo run");
        println!("\tcargo run [script]");
        process::exit(1);
    }

    //temporary for chapter 5 testing
    let expression = ast::Expr::Binary {
        left: Box::new(ast::Expr::Unary {
            operator: token::Token::new(token::TokenType::MINUS, String::from("-"), token::LiteralType::None, 1),
            right: Box::new(ast::Expr::Literal {
                value: token::LiteralType::Number(123.0)
            })
        }),
        operator: (token::Token::new(token::TokenType::STAR, String::from("*"), token::LiteralType::None, 1)),
        right: Box::new(ast::Expr::Grouping {
            expression: Box::new(ast::Expr::Literal {
                value: token::LiteralType::Number(45.67)
            })
        })
    };
    println!("{}", ast::ast_print_as_lisp(&expression));

    /*
    let mut compiler = lox::Lox::new();

    if args.len() == 2 {
        let _ = compiler.run_file(args.get(1).unwrap());
    } else {
        compiler.run_prompt();
    }
    */
}
