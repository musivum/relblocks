//! The vocabulary every integer kernel family shares: the comparison and
//! arithmetic operations and the arithmetic failure.
//!
//! The families ([`crate::int32`] and [`crate::int64`]) keep their own
//! vector code, whose lanes differ, and share the drivers around it; what
//! they share here is the meaning of an operation and its error, whose type
//! tells it from a misuse of a call.

use std::fmt;

/// A comparison of the value on the left with the one on the right.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CompareOp {
    /// Equal (`=`).
    Eq,
    /// Not equal (`!=`).
    Ne,
    /// Less than (`<`).
    Lt,
    /// Less than or equal (`<=`).
    Le,
    /// Greater than (`>`).
    Gt,
    /// Greater than or equal (`>=`).
    Ge,
}

/// A binary integer operation, by PostgreSQL's rules: a result past the
/// range of its type and a zero divisor are errors, and `x % -1` is 0.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ArithOp {
    /// `+`
    Add,
    /// `-`
    Sub,
    /// `*`
    Mul,
    /// `/`, truncating toward zero.
    Div,
    /// `%`, with the dividend's sign.
    Mod,
}

/// A result that integer arithmetic does not have. The text of a result out
/// of range names its type as Rust does; a caller whose users know the
/// types by other names words the error by its variant.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ArithmeticError {
    /// An `i32` result does not fit.
    I32OutOfRange,
    /// An `i64` result does not fit.
    I64OutOfRange,
    /// A zero divisor.
    DivisionByZero,
    /// An `i16` result does not fit. Last, so that the
    /// earlier variants keep their values in the code that returns them.
    I16OutOfRange,
}

impl fmt::Display for ArithmeticError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::I32OutOfRange => "i32 out of range",
            Self::I64OutOfRange => "i64 out of range",
            Self::I16OutOfRange => "i16 out of range",
            Self::DivisionByZero => "division by zero",
        })
    }
}

impl std::error::Error for ArithmeticError {}
