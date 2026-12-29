//! Kernels of `i32`, signed integers of 32 bits: comparisons
//! ([`filter`]), aggregates ([`sum`], [`min`], [`max`]; the count is
//! [`crate::count::count`]'s), arithmetic ([`arith_scalar`],
//! [`arith_scalar_left`], [`arith_columns`]) and key hashes ([`hash`],
//! [`hash_next`]).
//!
//! A value kept in 32 bits need not be a number, a date for one: the
//! caller, who knows the type, chooses a kernel by the type and the
//! operation, not by the storage.

// The drivers of the kernels are shared with int64 in crate::int, generic
// over the lane type; the family's own is its lane (lane.rs): how a word
// holds an i32, its operations and their error, and the vector code of a
// whole word.

mod aggregate;
mod arith;
mod compare;
pub(crate) mod divisor;
mod filter;
pub(crate) mod hash;
mod lane;

pub use crate::ops::{ArithOp, ArithmeticError, CompareOp};
pub use aggregate::{max, min, sum};
pub(crate) use arith::Side;
pub use arith::{arith_columns, arith_scalar, arith_scalar_left};
pub use compare::compare_columns;
pub(crate) use divisor::Divisor;
pub use filter::filter;
pub use hash::{NullKeys, hash, hash_combine, hash_next, murmurhash32};
