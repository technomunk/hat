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

impl<I, P> Into<Instruction<I, P>> for Add {
    fn into(self) -> Instruction<I, P> {
        Instruction::Add(self)
    }
}

impl Display for Add {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "add {} {} {}", self.result, self.a, self.b)
    }
}

impl<I, P> Into<Instruction<I, P>> for AddImmediate<I> {
    fn into(self) -> Instruction<I, P> {
        Instruction::AddImmediate(self)
    }
}

impl<T: Display> Display for AddImmediate<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "add {} {} {}", self.result, self.a, self.b)
    }
}
