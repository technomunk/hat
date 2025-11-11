pub mod io;
pub mod math;
pub mod operand;
pub mod parse;

/// Instruction set. Note that the implementation is generic over
///
/// I: immediate value size
/// P: port size
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instruction<I, P> {
    Add(math::Add),
    AddImmediate(math::AddImmediate<I>),
    Get(io::Get),
    GetImmediate(io::GetImmediate<P>),
    Put(io::Put),
    PutImmediate(io::PutImmediate<P>),
}
