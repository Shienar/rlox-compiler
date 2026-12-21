use crate::value::{Value, ValueArray};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
#[allow(non_camel_case_types)]
pub enum OpCode {
    OP_RETURN = 1,
    OP_CONSTANT,
    OP_NEGATE,
    OP_ADD,
    OP_SUBTRACT,
    OP_MULTIPLY,
    OP_DIVIDE,
}

pub struct Chunk {
    chunks: Vec<u8>,
    lines: Vec<usize>,
    values: ValueArray,
}

impl Chunk {
    pub fn new() -> Self {
        Self {
            chunks: Vec::new(),
            lines: Vec::new(),
            values: ValueArray::new(),
        }
    }
}

impl Chunk
{
    pub fn get_chunk(&self, index: usize) -> Option<&u8> {
        self.chunks.get(index)
    }

    pub fn chunk_count(&self) -> usize {
        self.chunks.len()
    }

    pub fn get_line(&self, index: usize) -> Option<&usize> {
        self.lines.get(index)
    }

    pub fn get_value(&self, index: usize) -> Option<&Value> {
        self.values.get(index)
    }

    pub fn write(&mut self, byte: u8, line: usize) {
        self.chunks.push(byte);
        self.lines.push(line);
    }

    pub fn disassemble(&self, name: &str) {
        let header: String = format!("=={} {} {}==", "=".repeat((37 - name.len()) / 2), name, "=".repeat((37 - name.len()) / 2));
        println!("{}", header);

        let mut index: usize = 0;
        loop {
            if index >= self.chunks.len() {
                break;
            }

            index = self.disassemble_instruction(index);
        }

        println!("{}", "=".repeat(header.len()));
    }

    pub fn disassemble_instruction(&self, offset: usize) -> usize {
        print!("{:04} ", offset);
        if offset > 0 && self.lines[offset] == self.lines[offset - 1] {
            print!("   | ");
        } else {
            print!("{:4} ", self.lines[offset]);
        }

        let instruction: u8 = self.chunks[offset];
        match instruction {
            x if x == OpCode::OP_RETURN as u8 => self.simple_instruction("OP_RETURN", offset),
            x if x == OpCode::OP_CONSTANT as u8 => self.constant_instruction("OP_CONSTANT", offset),
            x if x == OpCode::OP_NEGATE as u8 => self.simple_instruction("OP_NEGATE", offset),
            x if x == OpCode::OP_ADD as u8 => self.simple_instruction("OP_ADD", offset),
            x if x == OpCode::OP_SUBTRACT as u8 => self.simple_instruction("OP_SUBTRACT", offset),
            x if x == OpCode::OP_MULTIPLY as u8 => self.simple_instruction("OP_MULTIPLY", offset),
            x if x == OpCode::OP_DIVIDE as u8 => self.simple_instruction("OP_DIVIDE", offset),
            _ => {
                println!("Unknown opcode {}", instruction);
                offset + 1
            }
        }
    }

    fn simple_instruction(&self, name: &str, offset: usize) -> usize {
        println!("{}", name);
        offset + 1
    }


    fn constant_instruction(&self, name: &str, offset: usize) -> usize {
        let constant: u8 = self.chunks[offset + 1];
        print!("{:<16} {:04} ", name, constant);
        print!("{}", self.values.get(constant as usize).expect(&format!("{} outside of array of length {}", offset, self.values.count())));
        print!("\n");

        offset + 2
    }

    pub fn add_constant(&mut self, value: Value) -> usize {
        self.values.write(value);
        self.values.count() - 1
    }
}