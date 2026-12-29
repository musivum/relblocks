//! Kernels of `i64`, signed integers of 64 bits: comparisons
//! ([`filter`], [`compare_columns`]), arithmetic ([`arith_scalar`],
//! [`arith_scalar_left`], [`arith_columns`]), aggregates ([`min`], [`max`];
//! the count is [`crate::count::count`]'s, and there is no sum, which may
//! pass an i64: [`crate::decimal::sum_terms`] adds i64 values exactly, up
//! to a bound past which it leaves rows to the caller)
//! and key hashes ([`hash`], [`hash_next`]), which agree with the i32
//! hashes on the i32 range.
//!
//! A value kept in 64 bits need not be a number, a timestamp for one: the
//! caller, who knows the type, chooses a kernel by the type and the
//! operation, not by the storage.

// The family shares with int32 the vocabulary of crate::ops and every
// driver, in crate::int, generic over the lane type: the choice between
// whole words and rows, the row loops and the loops over whole words. What
// stays the family's own is its lane (lane.rs): how a word of 8
// bytes holds an i64 (whole), its operations and their error, and the vector code of
// a whole word, whose lanes and gaps differ (NEON has no 64-bit
// multiplication, so * and a prepared division go lane by lane).

mod aggregate;
mod arith;
mod compare;
mod divisor;
mod filter;
mod hash;
mod lane;

pub use aggregate::{max, min};
pub(crate) use arith::Side;
pub use arith::{arith_columns, arith_scalar, arith_scalar_left};
pub use compare::compare_columns;
pub(crate) use divisor::Divisor;
pub use filter::filter;
pub use hash::{NullKeys, fold, hash, hash_combine, hash_next, murmurhash32};

pub use crate::ops::{ArithOp, ArithmeticError, CompareOp};
