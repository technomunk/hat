use std::fmt::Display;

use crate::instruction::Instruction;

use super::operand::{Int, Reg};

/// Instruction for adding a and b and storing the result in provided register
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Add {
    pub result: Reg,
    pub a: Reg,
    pub b: Reg,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddImmediate<T> {
    pub result: Reg,
    pub a: Reg,
    pub b: Int<T>,
}

impl<T> Into<Instruction<T>> for Add {
    fn into(self) -> Instruction<T> {
        Instruction::Add(self)
    }
}

impl Display for Add {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "add {} {} {}", self.result, self.a, self.b)
    }
}

impl<T> Into<Instruction<T>> for AddImmediate<T> {
    fn into(self) -> Instruction<T> {
        Instruction::AddImmediate(self)
    }
}

impl<T: Display> Display for AddImmediate<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "add {} {} {}", self.result, self.a, self.b)
    }
}
