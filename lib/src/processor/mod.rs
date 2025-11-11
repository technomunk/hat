use std::{
    fmt::Display,
    ops::{Index, IndexMut},
};

use crate::instruction::operand::Reg;

pub mod exec;
pub mod hardware;

#[derive(Debug, Default)]
pub struct Processor {
    registers: [u32; 4],
    instruction: u32,
}

impl Display for Processor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (ri, r) in self.registers.iter().enumerate() {
            write!(f, "r{}: {}\n", ri, r)?;
        }
        Ok(())
    }
}

impl Index<Reg> for Processor {
    type Output = u32;

    #[inline]
    fn index(&self, index: Reg) -> &Self::Output {
        &self.registers[index.0 as usize]
    }
}

impl IndexMut<Reg> for Processor {
    #[inline]
    fn index_mut(&mut self, index: Reg) -> &mut Self::Output {
        &mut self.registers[index.0 as usize]
    }
}

impl Processor {
    #[inline]
    pub fn inc_ip(&mut self) {
        self.instruction += 1;
    }

    #[inline]
    pub fn set_ip(&mut self, value: u32) {
        self.instruction = value
    }
}
