use std::{error::Error, fmt::Display, num::ParseIntError, str::FromStr};

use super::{
    Instruction, io, math,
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

impl TakeFrom for io::Get {
    fn take_from<'a>(iter: &mut impl Iterator<Item = &'a str>) -> Result<Self, ParseError> {
        Ok(Self {
            dest: Reg::take_from(iter)?,
            port: Reg::take_from(iter)?,
        })
    }
}

impl<T: FromStr<Err = ParseIntError>> TakeFrom for io::GetImmediate<T> {
    fn take_from<'a>(iter: &mut impl Iterator<Item = &'a str>) -> Result<Self, ParseError> {
        Ok(Self {
            dest: Reg::take_from(iter)?,
            port: Int::take_from(iter)?,
        })
    }
}

impl TakeFrom for io::Put {
    fn take_from<'a>(iter: &mut impl Iterator<Item = &'a str>) -> Result<Self, ParseError> {
        Ok(Self {
            port: Reg::take_from(iter)?,
            src: Reg::take_from(iter)?,
        })
    }
}

impl<T: FromStr<Err = ParseIntError>> TakeFrom for io::PutImmediate<T> {
    fn take_from<'a>(iter: &mut impl Iterator<Item = &'a str>) -> Result<Self, ParseError> {
        Ok(Self {
            port: Int::take_from(iter)?,
            src: Reg::take_from(iter)?,
        })
    }
}

impl<I: FromStr<Err = ParseIntError>, P: FromStr<Err = ParseIntError>> TakeFrom
    for Instruction<I, P>
{
    fn take_from<'a>(iter: &mut impl Iterator<Item = &'a str>) -> Result<Self, ParseError> {
        match iter.next().ok_or(ParseError::MissingOperation)? {
            "add" => Ok(math::Add::take_from(iter)?.into()),
            "addi" => Ok(math::AddImmediate::take_from(iter)?.into()),
            "get" => Ok(io::Get::take_from(iter)?.into()),
            "geti" => Ok(io::GetImmediate::take_from(iter)?.into()),
            "put" => Ok(io::Put::take_from(iter)?.into()),
            "puti" => Ok(io::PutImmediate::take_from(iter)?.into()),
            other => Err(ParseError::UnknownOperation(other.into())),
        }
    }
}

impl<I: FromStr<Err = ParseIntError>, P: FromStr<Err = ParseIntError>> Instruction<I, P> {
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

    type Instr = Instruction<u32, u16>;

    macro_rules! parsing_tests {
        ($($name:ident: $instr:expr => $value:expr,)*) => {
        $(
            #[test]
            fn $name() {
                let parsed = Instr::parse_single(stringify!(instr)).unwrap();
                assert_eq!(parsed, $value.into());
            }
        )*
        };
    }

    parsing_tests! {
        test_add: "add r0 r1 r2" => math::Add{ result: Reg(0), a: Reg(1), b: Reg(2)},
        test_addi: "addi r0 r1 42" => math::AddImmediate{ result: Reg(0), a: Reg(1), b: Int(42) },
        test_get: "get r0 r1" => io::Get{ dest: Reg(0), port: Reg(0) },
        test_geti: "geti r0 1" => io::GetImmediate{ dest: Reg(0), port: Int(0) },
        test_put: "get r0 r1" => io::Put{ port: Reg(0), src: Reg(1) },
        test_puti: "get 0 r1" => io::PutImmediate{ port: Int(1), src: Reg(0) },
    }
}
