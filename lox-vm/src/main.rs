use crate::chunk::{Chunk, OpCode};

mod chunk;
mod value;

fn main() {
    let mut chunk: Chunk = Chunk::new();

    for line in (1..=31).step_by(5) {
        let constant: usize = chunk.add_constant(3.0 * line as f64);
        chunk.write(OpCode::OP_CONSTANT as u8, line);
        chunk.write(constant as u8, line);
    }

    chunk.write(OpCode::OP_RETURN as u8, 7);
    chunk.disassemble("Example");
}
