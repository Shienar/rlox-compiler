use std::env;
use std::process;

mod lox;
mod token;
mod ast;
mod parser;
mod interpreter;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() > 2 {
        println!("Error!");
        println!("Usage:");
        println!("\tcargo run");
        println!("\tcargo run [script]");
        process::exit(1);
    }

    let mut compiler = lox::Lox::new();

    if args.len() == 2 {
        let _ = compiler.run_file(args.get(1).unwrap());
    } else {
        compiler.run_prompt();
    }
}
