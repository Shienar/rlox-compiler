use crate::{chunk::{Chunk, OpCode}, compiler::compile, value::Value};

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

pub struct VirtualMachine {
    chunk: Chunk,
    instruction_index: usize,
    stack: Vec<Value>,
}

impl VirtualMachine {
    pub fn new(chunk: Chunk) -> Self {
        Self {
            chunk,
            instruction_index: 0,
            stack: Vec::with_capacity(256),
        }
    }

    pub fn interpret(&mut self, source_code: String) -> Result<(), InterpretError> {
        compile(source_code);
        Ok(())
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
                x if x == OpCode::OP_RETURN as u8 => {
                    println!("{}", self.stack.pop().ok_or(InterpretError::compile_error("Cannot return a value from empty stack.".to_string()))?);
                    return Ok(());
                },
                x if x == OpCode::OP_CONSTANT as u8 => {
                    let constant: Value = self.read_constant()?;
                    self.stack.push(constant);
                },
                x if x == OpCode::OP_NEGATE as u8 => {
                    let value: Value = -self.stack.pop().ok_or(InterpretError::compile_error("No value on stack to negate.".to_string()))?;
                    self.stack.push(value);
                },
                x if x == OpCode::OP_ADD as u8 => binary_op!(+),
                x if x == OpCode::OP_SUBTRACT as u8 => binary_op!(-),
                x if x == OpCode::OP_MULTIPLY as u8 => binary_op!(*),
                x if x == OpCode::OP_DIVIDE as u8 => binary_op!(/),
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