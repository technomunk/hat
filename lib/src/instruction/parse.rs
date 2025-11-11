use std::{error::Error, fmt::Display, num::ParseIntError, str::FromStr};

use super::{
    Instruction, math,
    operand::{Int, ParseOperandError, Reg},
};

#[derive(Debug)]
pub enum ParseError {
    MissingReg,
    MissingInt,
    MissingOperation,
    Reg(ParseOperandError),
    Int(ParseOperandError),
    UnknownOperation(String),
    TooLong,
}

impl Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseError::MissingReg => write!(f, "Missing register"),
            ParseError::MissingInt => write!(f, "Missing immediate value"),
            ParseError::MissingOperation => write!(f, "Missing operation to perform"),
            ParseError::Reg(err) => err.fmt(f),
            ParseError::Int(err) => err.fmt(f),
            ParseError::UnknownOperation(op) => write!(f, "Unknown operation: {}", op),
            ParseError::TooLong => {
                write!(
                    f,
                    "Expected just a single operation, but got more information!"
                )
            }
        }
    }
}

impl Error for ParseError {
    fn cause(&self) -> Option<&dyn Error> {
        match self {
            ParseError::Reg(err) => Some(err),
            ParseError::Int(err) => Some(err),
            _ => None,
        }
    }
}

trait TakeFrom: Sized {
    fn take_from<'a>(iter: &mut impl Iterator<Item = &'a str>) -> Result<Self, ParseError>;
}

impl TakeFrom for Reg {
    fn take_from<'a>(iter: &mut impl Iterator<Item = &'a str>) -> Result<Self, ParseError> {
        iter.next()
            .ok_or(ParseError::MissingReg)?
            .parse()
            .map_err(|e| ParseError::Reg(e))
    }
}

impl<T: FromStr<Err = ParseIntError>> TakeFrom for Int<T> {
    fn take_from<'a>(iter: &mut impl Iterator<Item = &'a str>) -> Result<Self, ParseError> {
        iter.next()
            .ok_or(ParseError::MissingInt)?
            .parse()
            .map_err(|e| ParseError::Int(e))
    }
}

impl TakeFrom for math::Add {
    fn take_from<'a>(iter: &mut impl Iterator<Item = &'a str>) -> Result<Self, ParseError> {
        Ok(Self {
            result: Reg::take_from(iter)?,
            a: Reg::take_from(iter)?,
            b: Reg::take_from(iter)?,
        })
    }
}

impl<T: FromStr<Err = ParseIntError>> TakeFrom for math::AddImmediate<T> {
    fn take_from<'a>(iter: &mut impl Iterator<Item = &'a str>) -> Result<Self, ParseError> {
        Ok(Self {
            result: Reg::take_from(iter)?,
            a: Reg::take_from(iter)?,
            b: Int::take_from(iter)?,
        })
    }
}

impl<T: FromStr<Err = ParseIntError>> TakeFrom for Instruction<T> {
    fn take_from<'a>(iter: &mut impl Iterator<Item = &'a str>) -> Result<Self, ParseError> {
        match iter.next().ok_or(ParseError::MissingOperation)? {
            "add" => Ok(math::Add::take_from(iter)?.into()),
            "addi" => Ok(math::AddImmediate::take_from(iter)?.into()),
            other => Err(ParseError::UnknownOperation(other.into())),
        }
    }
}

impl<T: FromStr<Err = ParseIntError>> Instruction<T> {
    pub fn parse_single(s: &str) -> Result<Self, ParseError> {
        Self::take_from(&mut s.split_whitespace())
    }

    pub fn parse_all(s: &str) -> Result<Vec<Self>, ParseError> {
        let mut result = Vec::new();
        let mut iter = s.split_whitespace();
        loop {
            let r = Self::take_from(&mut iter);
            match r {
                Ok(i) => result.push(i),
                Err(ParseError::MissingOperation) => return Ok(result),
                Err(e) => return Err(e),
            }
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    type Instr = Instruction<u32>;

    #[test]
    fn test_add() {
        let instr = Instr::parse_single("add r0 r1 r2").unwrap();
        assert_eq!(
            instr,
            Instr::Add(math::Add {
                result: Reg(0),
                a: Reg(1),
                b: Reg(2),
            })
        );
    }

    #[test]
    fn test_addi() {
        let instr = Instr::parse_single("addi r0 r1 42").unwrap();
        assert_eq!(
            instr,
            Instr::AddImmediate(math::AddImmediate {
                result: Reg(0),
                a: Reg(1),
                b: Int(42),
            })
        );
    }
}
