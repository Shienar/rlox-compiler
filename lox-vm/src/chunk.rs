use crate::value::{Value, ValueArray};



#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
#[allow(non_camel_case_types)]
pub enum OpCode {
    OP_RETURN = 1,
    OP_CONSTANT = 2,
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
    pub fn write(&mut self, byte: u8, line: usize) {
        self.chunks.push(byte);
        self.lines.push(line);
    }

    pub fn disassemble(&self, name: &str) {
        println!("== {} ==", name);

        let mut index: usize = 0;
        loop {
            if index >= self.chunks.len() {
                break;
            }

            index = self.disassemble_instruction(index);
        }
    }

    fn disassemble_instruction(&self, offset: usize) -> usize {
        print!("{:04} ", offset);
        if offset > 0 && self.lines[offset] == self.lines[offset - 1] {
            print!("   | ");
        } else {
            print!("{:4} ", self.lines[offset]);
        }

        let instruction: u8 = self.chunks[offset];
        match instruction {
            x if x == OpCode::OP_RETURN as u8 => self.simple_instruction("OP_RETURN", offset),
            x if x == OpCode::OP_CONSTANT as u8 => self.constant_instruction("CONSTANT", offset),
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
        self.print_value(self.values.get(constant as usize).expect(&format!("{} outside of array of length {}", offset, self.values.count())));
        print!("\n");

        offset + 2
    }

    fn print_value(&self, value: &f64) {
        print!("{:}", value);
    }

    pub fn add_constant(&mut self, value: Value) -> usize {
        self.values.write(value);
        self.values.count() - 1
    }
}