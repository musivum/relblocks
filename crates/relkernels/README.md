# relkernels

The inner loops of a relational engine that runs a query a batch at a
time, where a batch is a group of rows kept by columns. The functions,
called kernels, filter, compute, add up, hash and look up integers,
compute exactly with decimals of at most 18 digits, and compare, match
and cut strings. Integers go through vector code, NEON or AVX2, 64 rows
at once, where a column's storage allows it.

- **The caller's columns.** A kernel of integers reads a column through
  the trait `ColumnReader`, which the caller implements over its own
  storage. One value a row is enough; a column that keeps its values in
  an array can hand over 64 of them for the vector code. The kernels of
  decimals and of strings ask for a row's value through small traits of
  their own.
- **Masks of rows.** Which rows a call looks at, and which of them are
  not NULL, are masks with a bit a row. A filter clears the bits of the
  rows that fail it.
- **No guesses.** A decimal of more digits, or a string the caller
  cannot give in place, is left to the caller, and a mask tells which
  rows those are. An overflow of integers or a zero divisor fails the
  call, with an error of a type of its own.
- **No memory allocated.** The results go to arrays of the caller. Only
  an error and the parsing or the copy of a LIKE pattern may allocate.

Where SQL engines differ, such as in the rounding of a decimal or in the
trailing spaces of `char(n)`, the results are PostgreSQL's, and the text
of the function says so.

It is a part for an executor that runs a query over batches of rows. It
depends on no database; the masks of rows are those of [relhash], its
hash table. Like it, it builds for targets of 64-bit pointers alone.

## Words and primitive types

A kernel works on a primitive type of Rust, and the caller says which of
its own types is kept as which:

- **`i32`**: comparison with a constant and of two columns, `+`, `-`,
  `*`, `/` and `%`, the sum (as an `i64`, of at most 2^31 rows a call),
  the least and the greatest, and hashes of keys (`int32`).
- **`i64`**: the same (`int64`), but for the sum, which may pass an
  `i64`: `decimal::sum_terms` adds integers exactly, in an `i128`.
- **Integers of 16 bits**, sign-extended into an `i32`: arithmetic whose
  result is checked to fit 16 bits (`smallint`). The rest is that of
  `i32`.
- **Decimals**: an `i64` of at most 18 digits and a scale, how many
  digits come after the point, at most 36 (`decimal`): comparison, `+`,
  `-`, `*`, the negative and the absolute value, casts to `i32` and
  `i64`, the least, the greatest and the sum. There is no division. A
  sum is an `i128` below 10^36 and takes scales up to 18.
- **Strings**: bytes, `&[u8]`, in UTF-8 or in an encoding of one byte a
  character, at most 2^31 - 1 bytes each (`text`): whether two are equal
  byte by byte, `starts_with`, LIKE with `%` alone and at most 32
  pieces, lengths, the bounds of a substring and of a trim, and words to
  sort by. None compares by a collation.
- `x IN (…)` takes `i32` and `i64` (`set`), its constants sorted and each
  given once; a cast turns one into the other (`cast`); and a count takes
  a value of any type, since it looks only at the NULLs (`count`).

What a kernel of decimals or of strings cannot take, such as a result of
more digits, a term past the bound of a sum or a string that is not in
place, it leaves out and marks in the mask `rest`: the caller computes
those rows by its own means, and an answer without them is wrong.

A date, a timestamp or a boolean that the caller keeps as an `i32` or an
`i64` is compared, hashed and looked up as that integer. A `u8`, a `u16`
or a `u32` goes as a wider signed integer, and there is no kernel for a
`u64` past the greatest `i64`. There are none of floats and none that
know a calendar: for these `source::map_rows` runs the caller's own
function of one row, of one argument or two, over a batch.

Some names in the crate are those of PostgreSQL's types: `int4` is
`i32`, `int8` and `bigint` are `i64`, `smallint` is an integer of 16
bits, `bpchar` is `char(n)`, a string whose trailing spaces do not
count, and `Datum` is a word of 8 bytes that holds a value.

The vector code reads a column's integers from memory in one of two
forms, 64 rows at a time (`WordBlock`):

- **dense**: the values side by side, 4 or 8 bytes each, and a `u64`
  whose bits are the rows that are not NULL;
- **a word a row**: a `u64` for each value, whatever its type, with an
  `i32` in its low 32 bits, and a `bool` for NULL.

A column in any other form gives its values one at a time.

## An example

`SELECT sum(price) ... WHERE quantity >= 10` over a batch of four rows,
in columns of the caller's own form: an `Option` a row, `None` for NULL.

```rust
use anyhow::{Context, Result};
use relkernels::int32::{CompareOp, filter, sum};
use relkernels::{ColumnReader, RowMask, WordValues};

struct Column(Vec<Option<i32>>);

impl ColumnReader for Column {
    type Value = i32;

    fn nrows(&self) -> usize {
        self.0.len()
    }

    fn get(&self, row: usize) -> Result<Option<i32>> {
        self.0.get(row).copied().context("a row past the column")
    }

    // The rows of one word of 64 whose bits `selected` has. Every row of
    // this column is ready to be read, which the full mask says.
    fn word_values(
        &self,
        word: usize,
        selected: u64,
    ) -> Result<impl Iterator<Item = (usize, Option<i32>)>> {
        WordValues::try_new(self.nrows(), word, selected, u64::MAX, |row| self.0[row])
    }
}

fn main() -> Result<()> {
    let quantity = Column(vec![Some(12), Some(3), None, Some(40)]);
    let price = Column(vec![Some(100), Some(7), Some(9), Some(250)]);

    // Every row of the batch, and then those that pass the filter.
    let mut words = [0b1111];
    let mut rows = RowMask::try_new(4, &mut words)?;
    filter(&quantity, &mut rows, CompareOp::Ge, 10)?;
    assert_eq!(rows.as_view().selected_rows().collect::<Vec<_>>(), [0, 3]);

    assert_eq!(sum(&price, &rows.as_view())?, Some(350));
    Ok(())
}
```

The [design] says how the kernels are built and why, for those who
change them; a caller does not need it.

[relhash]: https://github.com/musivum/relblocks/tree/main/crates/relhash
[design]: https://github.com/musivum/relblocks/blob/main/openspec/specs/relkernels/design.md
