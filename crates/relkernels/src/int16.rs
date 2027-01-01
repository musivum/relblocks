//! Arithmetic of 16-bit integers that are kept as `i32`, sign-extended:
//! every value is read and written so, and every result must fit 16 bits,
//! -32768 to 32767. The operations are `+`, `-`, `*`, `/` and `%` of two
//! such integers, and with them `-x`, which is `0 - x`. One use takes any
//! `i32`: `x + 0`, the cast of an `i32` to 16 bits.
//!
//! No operation of two 16-bit integers overflows an `i32`: these are the
//! kernels of [`crate::int32`] with a check of the range. A result past it
//! fails with [`I16OutOfRange`], as in PostgreSQL; other
//! engines may widen the result instead. The check is part of each row's
//! step and of each whole word's vector code, so the call fails with the
//! error of the first row that fails in row order, a range error or a
//! division by zero. Otherwise the kernels are [`crate::int32`]'s: the
//! same shapes, rules, NULLs, buffers and errors of a misuse. In `x + 0`
//! the `i32` sum cannot overflow, and the check refuses an `x` past 16
//! bits. Any other operand past them is a misuse, whose result is
//! unspecified.
//!
//! [`I16OutOfRange`]: crate::ops::ArithmeticError::I16OutOfRange

use std::mem::MaybeUninit;

use crate::{ColumnReader, RowMask, RowMaskView};
use anyhow::Result;

use crate::int::Smallint;
use crate::ops::ArithOp;

/// `column op scalar` for the selected rows into `values` and `non_nulls`,
/// a result of 16 bits, by the rules of [`crate::int32::arith_scalar`].
///
/// # Errors
///
/// As [`crate::int32::arith_scalar`], and
/// [`I16OutOfRange`](crate::ops::ArithmeticError::I16OutOfRange) for a
/// result past the range.
///
/// ```
/// use std::mem::MaybeUninit;
/// use relkernels::{ColumnView, RowMask, RowMaskView};
/// use relkernels::int16::arith_scalar;
/// use relkernels::ops::{ArithOp, ArithmeticError};
///
/// let values = [32000, -5, 7];
/// let column = ColumnView::try_new(&values, None)?;
/// let rows = RowMaskView::try_new(3, &[0b110])?;
/// let mut out = [MaybeUninit::uninit(); 3];
/// let mut out_words = [0];
/// let mut out_non_nulls = RowMask::try_new(3, &mut out_words)?;
/// arith_scalar(ArithOp::Mul, &column, 1000, &rows, &mut out, &mut out_non_nulls)?;
/// // SAFETY: rows 1 and 2 are selected and non-NULL, so they were written.
/// assert_eq!(unsafe { (out[1].assume_init(), out[2].assume_init()) }, (-5000, 7000));
/// let rows = RowMaskView::try_new(3, &[0b111])?;
/// let error = arith_scalar(ArithOp::Mul, &column, 1000, &rows, &mut out, &mut out_non_nulls)
///     .unwrap_err();
/// assert_eq!(
///     error.downcast_ref::<ArithmeticError>(),
///     Some(&ArithmeticError::I16OutOfRange)
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
pub fn arith_scalar<C: ColumnReader<Value = i32>>(
    op: ArithOp,
    column: &C,
    scalar: i32,
    rows: &RowMaskView<'_>,
    values: &mut [MaybeUninit<i32>],
    non_nulls: &mut RowMask<'_>,
) -> Result<()> {
    crate::int::arith_scalar::<_, Smallint, _>(op, column, scalar, rows, values, non_nulls)
}

/// `scalar op column`, a result of 16 bits, as [`arith_scalar`].
///
/// # Errors
///
/// As for [`arith_scalar`].
pub fn arith_scalar_left<C: ColumnReader<Value = i32>>(
    op: ArithOp,
    scalar: i32,
    column: &C,
    rows: &RowMaskView<'_>,
    values: &mut [MaybeUninit<i32>],
    non_nulls: &mut RowMask<'_>,
) -> Result<()> {
    crate::int::arith_scalar_left::<_, Smallint, _>(op, scalar, column, rows, values, non_nulls)
}

/// `left op right` for two columns of the batch, a result of 16 bits, as
/// [`arith_scalar`].
///
/// # Errors
///
/// As for [`arith_scalar`].
pub fn arith_columns<L, R>(
    op: ArithOp,
    left: &L,
    right: &R,
    rows: &RowMaskView<'_>,
    values: &mut [MaybeUninit<i32>],
    non_nulls: &mut RowMask<'_>,
) -> Result<()>
where
    L: ColumnReader<Value = i32>,
    R: ColumnReader<Value = i32>,
{
    crate::int::arith_columns::<_, Smallint, _, _>(op, left, right, rows, values, non_nulls)
}
