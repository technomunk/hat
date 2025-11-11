use std::{
    error::Error,
    fmt::{Debug, Display},
    num::ParseIntError,
};

/// Register index
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Reg(pub u8);

/// Immediate integer value
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Int<T>(pub T);

impl std::fmt::Display for Reg {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "r{}", self.0)
    }
}

#[derive(Debug)]
pub enum ParseOperandError {
    InvalidPrefix { expected: char, actual: char },
    Int(ParseIntError),
    Empty,
}

impl From<ParseIntError> for ParseOperandError {
    fn from(value: ParseIntError) -> Self {
        Self::Int(value)
    }
}

impl Display for ParseOperandError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidPrefix { expected, actual } => {
                write!(
                    f,
                    "Invalid prefix (expected {}, actual: {})",
                    expected, actual
                )
            }
            Self::Int(err) => write!(f, "{}", err),
            Self::Empty => write!(f, "Provided string is empty!"),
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
        let (prefix, s) = take_prefix(s).ok_or(ParseOperandError::Empty)?;
        if prefix == 'r' || prefix == 'R' {
            Ok(s.parse()?)
        } else {
            Err(ParseOperandError::InvalidPrefix {
                expected: 'r',
                actual: prefix,
            })
        }
    }
}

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

fn take_prefix(s: &str) -> Option<(char, &str)> {
    s.char_indices().next().map(|(idx, ch)| (ch, &s[idx..]))
}
