use std::{
    error::Error,
    fmt::{Debug, Display},
    num::ParseIntError,
};

/// Register index
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Reg(pub u8);

impl std::fmt::Display for Reg {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "r{}", self.0)
    }
}

#[derive(Debug)]
pub enum ParseOperandError {
    InvalidPrefix { expected: char },
    Int(ParseIntError),
}

impl From<ParseIntError> for ParseOperandError {
    fn from(value: ParseIntError) -> Self {
        Self::Int(value)
    }
}

impl Display for ParseOperandError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseOperandError::InvalidPrefix { expected } => {
                write!(f, "Invalid prefix (expected {})", expected)
            }
            ParseOperandError::Int(err) => write!(f, "{}", err),
        }
    }
}

impl Error for ParseOperandError {
    fn cause(&self) -> Option<&dyn Error> {
        match self {
            ParseOperandError::Int(err) => Some(err),
            _ => None,
        }
    }
}

impl std::str::FromStr for Reg {
    type Err = ParseOperandError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(
            s.strip_prefix("r")
                .or(s.strip_prefix('R'))
                .ok_or(ParseOperandError::InvalidPrefix { expected: 'r' })?
                .parse()?,
        ))
    }
}

/// Immediate integer value
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Int<T>(pub T);

pub type I32 = Int<u32>;

impl<T: Display> Display for Int<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl<T> std::str::FromStr for Int<T>
where
    T: std::str::FromStr<Err = ParseIntError>,
{
    type Err = ParseOperandError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(s.parse()?))
    }
}
