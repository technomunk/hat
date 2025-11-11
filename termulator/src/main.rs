use std::io;

use hat::{
    instruction::Instruction,
    processor::{Processor, exec::ExecOn},
};

fn main() {
    let mut proc = Processor::default();
    let mut buffer = String::new();
    let stdin = io::stdin();

    while let Ok(_) = stdin.read_line(&mut buffer) {
        match Instruction::<u32>::parse_single(&buffer) {
            Ok(instr) => {
                instr.exec_on(&mut proc);
                println!("{}", proc);
            }
            Err(err) => println!("Error: {err}"),
        }
        buffer.clear();
    }
}
