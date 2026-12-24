use crate::scanner::{Scanner, Token, TokenType};

pub fn compile(source_text: String) {
    let mut scanner: Scanner = Scanner::new(source_text);

    let mut line: i32 = -1;
    loop {
        let token: Token = scanner.scan_token();
        if token.get_line() != line {
            print!("{:<4}", token.get_line());
            line = token.get_line();
        } else {
            print!("   | ");
        }

        println!("{:<2?} {}", token.get_kind(), token.get_lexeme());

        if token.get_kind() == TokenType::EOF {
            break;
        }
    }
}