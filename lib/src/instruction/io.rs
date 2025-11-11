use std::fmt::Display;

use crate::instruction::Instruction;

use super::operand::{Int, Reg};

/// Read the input from the port at given register address
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Get {
    pub dest: Reg,
    pub port: Reg,
}

/// Read the input from the provided port
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetImmediate<T> {
    pub dest: Reg,
    pub port: Int<T>,
}

/// Write to the port at given register address
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Put {
    pub port: Reg,
    pub src: Reg,
}

/// Write to the provided port
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PutImmediate<T> {
    pub port: Int<T>,
    pub src: Reg,
}

impl Display for Get {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "get {} {}", self.dest, self.port)
    }
}

impl<T: Display> Display for GetImmediate<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "geti {} {}", self.dest, self.port)
    }
}

impl Display for Put {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "put {} {}", self.port, self.src)
    }
}

impl<T: Display> Display for PutImmediate<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "puti {} {}", self.port, self.src)
    }
}

impl<I, P> Into<Instruction<I, P>> for Get {
    fn into(self) -> Instruction<I, P> {
        Instruction::Get(self)
    }
}

impl<I, P> Into<Instruction<I, P>> for GetImmediate<P> {
    fn into(self) -> Instruction<I, P> {
        Instruction::GetImmediate(self)
    }
}

impl<I, P> Into<Instruction<I, P>> for Put {
    fn into(self) -> Instruction<I, P> {
        Instruction::Put(self)
    }
}

impl<I, P> Into<Instruction<I, P>> for PutImmediate<P> {
    fn into(self) -> Instruction<I, P> {
        Instruction::PutImmediate(self)
    }
}
