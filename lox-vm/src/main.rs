#![allow(unused)]
use crate::chunk::{Chunk, OpCode};
use crate::vm::{InterpretError, InterpretErrorType, VirtualMachine};
use std::io::Write;
use std::{env, fs, io, process};

mod chunk;
mod value;
mod vm;
mod scanner;
mod parser;

fn main() {

    let args: Vec<String> = env::args().collect();
    match args.len() {
        1 => repl(),
        2 => run_file(args[1].clone()),
        _ => {
            eprintln!("Error! Usage:");
            eprintln!("\tcargo run [--features debug_trace_execution,debug_print_code] -- [path/to/script]");
            process::exit(64);
        }
    }
}

/// Read-Eval-Print Loop
pub fn repl() {
    let mut interpreter: VirtualMachine = VirtualMachine::new();
    loop {
        print!("> ");
        _ = io::stdout().flush();

        let mut input: String = String::new();
        match io::stdin().read_line(&mut input) {
            Ok(0) | Err(..) => break,
            Ok(..) => interpreter.interpret(input)
        };
    }
}

pub fn run_file(file_path: String) {
    let source_text: String = match fs::read_to_string(file_path) {
        Ok(s) => s,
        Err(e) => std::process::exit(74)
    };

    let mut interpreter: VirtualMachine = VirtualMachine::new();
    let interpret_result: Result<(), InterpretError> = interpreter.interpret(source_text);

    if let Err(interpret_error) = &interpret_result {
        match interpret_error.get_kind() {
            InterpretErrorType::COMPILE_ERROR => std::process::exit(65),
            InterpretErrorType::RUNTIME_ERROR => std::process::exit(70),
        }
    }
}