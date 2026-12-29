//! Hashes of i64 keys, compatible with the i32 hashes of
//! [`crate::int32::hash`].
//!
//! A key's hash is [`murmurhash32`] of its value folded to 32 bits
//! ([`fold`]): the low half xor the high half, the
//! high half inverted for negative values (`lo ^ (v >= 0 ? hi : !hi)`).
//! For a value inside the i32 range the high half is all zeros or all
//! ones and the fold gives the low half, the value read as `u32`, so an
//! i64 key hashes exactly like the i32 key of the same value: a join of
//! an i32 column with an i64 one uses one table, whose records keep keys
//! as i64 and compare them whole. The fold is not a bijection, so equal
//! hashes of i64 keys never prove the keys equal. Further keys combine
//! with [`hash_combine`]; NULL keys follow [`NullKeys`] as for i32, a NULL
//! under the group policy hashing like the i32 group key.
//!
//! Whole words of storage the column exposes are hashed with vector code
//! (NEON on AArch64, AVX2 on x86-64 where the processor has it), chosen by
//! the first word as for the i32 kernels; other words go row by row. The
//! contract of [`hash`] and [`hash_next`] is that of the i32 kernels:
//! `hashes` has the batch's row count and rows outside the valid mask hold
//! unspecified values; dimension errors come before any change, and a
//! reader error leaves the outputs partly written.

use crate::{ColumnReader, RowMask, RowMaskView};
use anyhow::Result;

pub use crate::int32::hash::{NullKeys, hash_combine, murmurhash32};

/// An `i64` folded to 32 bits, as PostgreSQL's `hashint8` folds it: its low
/// half xor its high half, the high half inverted for a negative value; the
/// value itself for values in the `i32` range.
#[inline(always)]
pub fn fold(value: i64) -> u32 {
    let low = value as u32;
    let high = (value >> 32) as u32;
    low ^ if value >= 0 { high } else { !high }
}

/// Hash the first key as [`crate::int32::hash`] does, its value folded to 32
/// bits by [`fold`]: a value inside the i32 range hashes as the i32 key of
/// the same value. The fold is not a bijection, so equal hashes of i64 keys
/// never prove the keys equal.
///
/// # Errors
///
/// As for [`crate::int32::hash`].
///
/// ```
/// use relkernels::{ColumnView, RowMask, RowMaskView};
/// use relkernels::{int32, int64};
///
/// let keys = [10_i64, -7, 1 << 40];
/// let column = ColumnView::try_new(&keys, None)?;
/// let rows = RowMaskView::try_new(3, &[0b111])?;
/// let mut hashes = [0; 3];
/// let mut words = [0];
/// let mut valid = RowMask::try_new(3, &mut words)?;
/// int64::hash(&column, &rows, int64::NullKeys::Reject, &mut hashes, &mut valid)?;
/// // Inside the i32 range an i64 hashes like the i32 of its value.
/// assert_eq!(hashes[0], int32::murmurhash32(10));
/// assert_eq!(hashes[1], int32::murmurhash32(-7_i32 as u32));
/// assert_eq!(hashes[2], int32::murmurhash32(1 << 8));
/// # Ok::<(), anyhow::Error>(())
/// ```
pub fn hash<C: ColumnReader<Value = i64>>(
    column: &C,
    rows: &RowMaskView<'_>,
    nulls: NullKeys,
    hashes: &mut [u32],
    valid: &mut RowMask<'_>,
) -> Result<()> {
    crate::int::hash(column, rows, nulls, hashes, valid)
}

/// Fold the next key into the hashes of the valid rows, narrowing `valid`
/// by the NULL policy. A row rejected before stays rejected.
///
/// # Errors
///
/// As for [`hash`].
pub fn hash_next<C: ColumnReader<Value = i64>>(
    column: &C,
    nulls: NullKeys,
    hashes: &mut [u32],
    valid: &mut RowMask<'_>,
) -> Result<()> {
    crate::int::hash_next(column, nulls, hashes, valid)
}
