# Changelog

What each version of the crate changes, and what a user must do to
move to it. Versions follow SemVer: before 1.0 a change that breaks
users raises the second number, and any other change the third.

## 0.1.1

### Added

- `TableMut::scan_piece`, a walk over the records that reads at most one
  chunk a call, so that a caller can do other work between two calls
  however many chunks the table has.

### Changed

- The crate's page says what goes into a table: keys of 8 bytes, with a
  bit for NULL, their hashes, and payloads of any bytes.
- The documentation says more exactly when a `Pass` and a `Cursor` are
  checked, and what a failed call of `TableMut::clear_key_piece` may
  have cleared already. The calls do what they did.

## 0.1.0

The first version on crates.io.

### Added

- The hash table of the joins and the groupings, in memory its caller
  gives: `Table` over blocks the caller owns, `OwnedTable` that owns
  its memory (feature `alloc`), its batches of rows put in and looked
  up at once, and its records, chains and payloads.
- Shared tables that several processes build and probe at once, a
  Bloom filter of the keys, the marks of a RIGHT or FULL join, the
  partitions of a table that spills, and the filters of counts.
- The masks of rows, `RowMask` and `RowMaskView`, and the crate's
  errors, `Error` and `Kind`.
