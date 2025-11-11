pub mod math;
pub mod operand;
pub mod parse;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instruction<T> {
    Add(math::Add),
    AddImmediate(math::AddImmediate<T>),
}
