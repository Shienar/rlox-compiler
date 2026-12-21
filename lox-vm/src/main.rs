#![allow(unused)]
use crate::chunk::{Chunk, OpCode};
use crate::vm::{VirtualMachine};

mod chunk;
mod value;
mod vm;

fn main() {

    let mut chunk: Chunk = Chunk::new();

    let mut constant: usize = chunk.add_constant(1.2);
    chunk.write( OpCode::OP_CONSTANT as u8, 1);
    chunk.write( constant as u8, 1);

    constant = chunk.add_constant(3.4);
    chunk.write( OpCode::OP_CONSTANT as u8, 1);
    chunk.write( constant as u8, 1);

    chunk.write( OpCode::OP_ADD as u8, 1);

    constant = chunk.add_constant(5.6);
    chunk.write( OpCode::OP_CONSTANT as u8, 1);
    chunk.write( constant as u8, 1);

    chunk.write( OpCode::OP_DIVIDE as u8, 1);

    chunk.write( OpCode::OP_NEGATE as u8, 1);

    chunk.write( OpCode::OP_RETURN as u8, 2);

    let mut vm: VirtualMachine = VirtualMachine::new(chunk);
    vm.disassemble("Dump");

    let _ = vm.interpret();
}
