use crate::{chunk::{Chunk, OpCode}, parser::{Parser, Precedence}, scanner::{Scanner, Token, TokenType}, value::Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
#[allow(non_camel_case_types)]
pub enum InterpretErrorType {
    COMPILE_ERROR,
    RUNTIME_ERROR,
}

pub struct InterpretError {
    kind: InterpretErrorType,
    msg: String,
}

impl InterpretError {
    pub fn compile_error(msg: String) -> Self {
        Self {
            kind: InterpretErrorType::COMPILE_ERROR,
            msg
        }
    }

    pub fn runtime_error(msg: String) -> Self {
        Self {
            kind: InterpretErrorType::RUNTIME_ERROR,
            msg
        }
    }

    pub fn get_kind(&self) -> &InterpretErrorType {
        &self.kind
    }
}

type ParseFn = fn(&mut VirtualMachine);

#[derive(Clone, Copy)]
pub struct ParseRule {
    prefix: Option<ParseFn>,
    infix: Option<ParseFn>,
    precedence: Precedence,
}

impl ParseRule {
    const fn new(prefix: Option<ParseFn>, infix: Option<ParseFn>, precedence: Precedence) -> Self {
        Self {
            prefix,
            infix,
            precedence,
        }
    }
}

pub struct VirtualMachine {
    chunk: Chunk,
    instruction_index: usize,
    stack: Vec<Value>,
    parser: Parser,
    scanner: Scanner,
    rules: [ParseRule; 40],
}

impl VirtualMachine {
    pub fn new() -> Self {
        let empty_rule: ParseRule = ParseRule::new(None, None, Precedence::NONE);
        let mut rules: [ParseRule; 40] = [empty_rule; 40];
        rules[TokenType::LEFT_PAREN as usize]   = ParseRule::new(Some(Self::grouping), None, Precedence::NONE);

        rules[TokenType::MINUS as usize]        = ParseRule::new(Some(Self::unary), Some(Self::binary), Precedence::TERM);
        rules[TokenType::PLUS as usize]         = ParseRule::new(None, Some(Self::binary), Precedence::TERM);
        rules[TokenType::SLASH as usize]        = ParseRule::new(None, Some(Self::binary), Precedence::FACTOR);
        rules[TokenType::STAR as usize]         = ParseRule::new(None, Some(Self::binary), Precedence::FACTOR);

        rules[TokenType::NUMBER as usize]       = ParseRule::new(Some(Self::number), None, Precedence::NONE);

        Self {
            chunk: Chunk::new(),
            instruction_index: 0,
            stack: Vec::with_capacity(256),
            parser: Parser::new(),
            scanner: Scanner::new("".to_string()),
            rules,
        }
    }

    fn reset(&mut self) {
        self.chunk.clear();
        self.instruction_index = 0;
        self.stack.clear();
        self.parser.reset();
        self.scanner.reload("".to_string());
    }

    pub fn interpret(&mut self, source_code: String) -> Result<(), InterpretError> {
        self.reset();
        self.compile(source_code)?;

        self.instruction_index = 0;

        self.run()
    }

    fn compile(&mut self, source_text: String) -> Result<bool, InterpretError> {
        self.scanner.reload(source_text);

        self.parser.reset_errors();
        self.parser.advance(&mut self.scanner);
        self.expression();
        self.parser.consume(TokenType::EOF, "Expect end of expression.".to_string(), &mut self.scanner);

        self.emit_return();

        #[cfg(feature = "debug_print_code")]
        {
            if !self.parser.had_error() {
                self.disassemble("code");
            }
        }

        Ok(!self.parser.had_error())
    }

    fn emit_byte(&mut self, byte: u8) {
        self.chunk.write(byte, self.parser.get_previous().get_line() as usize);
    }

    fn emit_return(&mut self) {
        self.emit_byte(OpCode::RETURN as u8);
    }

    fn emit_byte_pair(&mut self, byte_a: u8, byte_b: u8) {
        let line: usize = self.parser.get_previous().get_line() as usize;
        self.chunk.write(byte_a, line);
        self.chunk.write(byte_b, line);
    }

    fn emit_constant(&mut self, value: Value) {
        let constant: u8 = self.make_constant(value);
        self.emit_byte_pair(OpCode::CONSTANT as u8, constant);
    }

    fn make_constant(&mut self, value: Value) -> u8 {
        let constant: usize = self.chunk.add_constant(value);
        if constant > u8::MAX as usize {
            self.parser.error_at_previous(format!("Attempted to push a {}th constant. Out of bounds.", constant));
        }

        constant as u8
    }

    fn get_rule(&self, kind: TokenType) -> &ParseRule {
        self.rules.get(kind as usize)
            .expect(&format!("Rules should be defined for all values of TokenType, but is undefined for {}", kind as usize))
    }

    fn parse_precedence(&mut self, precedence: u8) {
        self.parser.advance(&mut self.scanner);
        let Some(prefix_rule) = self.get_rule(self.parser.get_previous().get_kind()).prefix else {
            self.parser.error_at_previous("Expect expression".to_string());
            return;
        };
        prefix_rule(self);

        while precedence <= self.get_rule(self.parser.get_current().get_kind()).precedence as u8 {
            self.parser.advance(&mut self.scanner);
            let Some(infix_rule) = self.get_rule(self.parser.get_previous().get_kind()).infix else {
                self.parser.error_at_previous("Expect infix".to_string());
                return;
            };
            infix_rule(self);
        }
    }

    fn expression(&mut self) {
        self.parse_precedence(Precedence::ASSIGNMENT as u8);
    }

    fn number(&mut self) {
        let text: String = self.parser.get_previous().get_lexeme();
        let value: Value = text.parse::<Value>().expect(&format!("Failed to parse a number token containing the text {text}"));
        self.emit_constant(value);
    }

    fn grouping(&mut self) {
        self.expression();
        self.parser.consume(TokenType::RIGHT_PAREN, "Expected ')' after expression.".to_string(), &mut self.scanner);
    }

    fn unary(&mut self) {
        self.parse_precedence(Precedence::UNARY as u8);

        let operator_type: TokenType = self.parser.get_previous().get_kind();
        self.expression();
        match operator_type {
            TokenType::MINUS => self.emit_byte(OpCode::NEGATE as u8),
            _ => unreachable!()
        }
    }

    fn binary(&mut self) {
        let operator: TokenType = self.parser.get_previous().get_kind();
        let rule: &ParseRule = self.get_rule(operator);
        self.parse_precedence(rule.precedence as u8 + 1);

        match operator {
            TokenType::PLUS => self.emit_byte(OpCode::ADD as u8),
            TokenType::MINUS => self.emit_byte(OpCode::SUBTRACT as u8),
            TokenType::STAR => self.emit_byte(OpCode::MULTIPLY as u8),
            TokenType::SLASH => self.emit_byte(OpCode::DIVIDE as u8),
            _ => unreachable!()
        }
    }

    pub fn disassemble(&self, name: &str) {
        self.chunk.disassemble(name);
    }

    fn run(&mut self) -> Result<(), InterpretError> {
        macro_rules! binary_op {
            ($op:tt) => {{
                let b: Value = self.stack.pop().ok_or(InterpretError::compile_error("Cannot return a value from empty stack.".to_string()))?;
                let a: Value = self.stack.pop().ok_or(InterpretError::compile_error("Cannot return a value from empty stack.".to_string()))?;
                self.stack.push(a $op b);
            }};
        }

        loop {
            #[cfg(feature = "debug_trace_execution")]
            {
                for value in &self.stack {
                    print!("[ {} ]", value);
                }
                println!("");

                self.chunk.disassemble_instruction(self.instruction_index);
            }

            let instruction: u8 = self.read_byte()?;

            match instruction {
                x if x == OpCode::RETURN as u8 => {
                    println!("{}", self.stack.pop().ok_or(InterpretError::compile_error("Cannot return a value from empty stack.".to_string()))?);
                    return Ok(());
                },
                x if x == OpCode::CONSTANT as u8 => {
                    let constant: Value = self.read_constant()?;
                    self.stack.push(constant);
                },
                x if x == OpCode::NEGATE as u8 => {
                    let value: Value = -self.stack.pop().ok_or(InterpretError::compile_error("No value on stack to negate.".to_string()))?;
                    self.stack.push(value);
                },
                x if x == OpCode::ADD as u8 => binary_op!(+),
                x if x == OpCode::SUBTRACT as u8 => binary_op!(-),
                x if x == OpCode::MULTIPLY as u8 => binary_op!(*),
                x if x == OpCode::DIVIDE as u8 => binary_op!(/),
                _ => (),
            }
        }
    }

    #[inline]
    fn read_byte(&mut self) -> Result<u8, InterpretError> {
        self.instruction_index += 1;
        Ok(self.chunk.get_chunk(self.instruction_index - 1)
                .ok_or(InterpretError::compile_error(format!("Cannot locate chunk at index {}, Chunk count is {}.", self.instruction_index - 1, self.chunk.chunk_count())))?
                    .clone())
    }

    #[inline]
    fn read_constant(&mut self) -> Result<Value, InterpretError> {
        let index: u8 = self.read_byte()?;
        Ok(self.chunk.get_value(index as usize)
                .ok_or(InterpretError::compile_error(format!("Cannot locate chunk at index {}, Chunk count is {}.", index, self.chunk.chunk_count())))?
                    .clone())
    }
}