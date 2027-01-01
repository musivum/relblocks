//! Hashes of i32 keys for hash joins, grouping and partitioning: what they
//! are and what the calls write is in the text of [`hash`] and of
//! [`hash_next`].
//!
//! When the first word of the selection is full or selects at least a dozen
//! rows and the column exposes its storage, the call hashes whole words with
//! vector code (NEON on AArch64, AVX2 on x86-64 where the processor has
//! it): every lane of the word, NULL lanes included (they get the group key
//! under the group policy and meaningless values, outside the valid mask,
//! under rejection). Single-row words, the tail and refused words go row by
//! row; every other call reads every word row by row.

use crate::hash::NullKeys;
use crate::{ColumnReader, RowMask, RowMaskView};
use anyhow::Result;

/// Hash the first key: `hashes[row]` for the selected rows and `valid` as
/// the selection narrowed by the NULL policy ([`NullKeys`]).
///
/// The hash of a key is [`fmix32`](crate::hash::fmix32) of its value read
/// as `u32`, not a database's own hash of its type, such as PostgreSQL's
/// `hashint4`. [`hash_next`] adds each further key, in their order, by
/// [`hash_combine`](crate::hash::hash_combine). The first is a bijection and the
/// second invertible in its second argument, so for i32 keys without NULL
/// equal hashes of rows whose keys are equal but for the last prove the last
/// equal too, and a caller need not compare it. A NULL that stays
/// ([`NullKeys::Group`]) hashes as the key -1640531527 does, so a caller
/// compares which keys are NULL. Any bits of a hash may choose a bucket or a
/// partition.
///
/// `hashes` and `valid` have the batch's row count. Rows outside `valid` hold
/// unspecified hashes, and the buffer may be reused across batches.
///
/// # Errors
///
/// Different row counts fail before any mutation. A reader error (an
/// unprepared selected row) fails the call with the outputs partly written.
///
/// ```
/// use relkernels::{ColumnView, RowMask, RowMaskView};
/// use relkernels::hash::{NullKeys, fmix32, hash_combine};
/// use relkernels::int32::{hash, hash_next};
///
/// let keys = [10, 20, 30];
/// let column = ColumnView::try_new(&keys, Some(RowMaskView::try_new(3, &[0b101])?))?;
/// let rows = RowMaskView::try_new(3, &[0b111])?;
/// let mut hashes = [0; 3];
/// let mut words = [0];
/// let mut valid = RowMask::try_new(3, &mut words)?;
/// hash(&column, &rows, NullKeys::Reject, &mut hashes, &mut valid)?;
/// assert_eq!(valid.as_view().get_word(0), Some(0b101));
/// assert_eq!(hashes[0], fmix32(10));
/// hash_next(&column, NullKeys::Reject, &mut hashes, &mut valid)?;
/// assert_eq!(hashes[2], hash_combine(fmix32(30), fmix32(30)));
/// # Ok::<(), anyhow::Error>(())
/// ```
pub fn hash<C: ColumnReader<Value = i32>>(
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
pub fn hash_next<C: ColumnReader<Value = i32>>(
    column: &C,
    nulls: NullKeys,
    hashes: &mut [u32],
    valid: &mut RowMask<'_>,
) -> Result<()> {
    crate::int::hash_next(column, nulls, hashes, valid)
}
