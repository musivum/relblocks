# Changelog

What each version of the crate changes, and what a user must do to
move to it. Versions follow SemVer: before 1.0 a change that breaks
users raises the second number, and any other change the third.

## 0.2.0

The crate speaks of Rust's types alone, where some of its names and of
its errors' texts were PostgreSQL's. What each function computes is as
before. The compiler finds every place to change but two: one that reads
the text of an error, and a `match` that names the variants of
`ArithmeticError` without their type, after `use ArithmeticError::*`. An
old name there is a new variable, which matches every error, and the
compiler only warns of it.

### Changed

- The casts and the conversions of decimals name Rust's types:
  - `cast::int4_to_int8` is `cast::i32_to_i64`;
  - `cast::int8_to_int4` is `cast::i64_to_i32`;
  - `decimal::to_int4` is `decimal::to_i32`;
  - `decimal::to_int8` is `decimal::to_i64`.
- The module `smallint` is `int16`.
- The variants of `ArithmeticError`, and their texts:
  - `IntegerOutOfRange` is `I32OutOfRange`, and its text, which was
    "integer out of range", is "i32 out of range";
  - `BigintOutOfRange` is `I64OutOfRange`, its text "i64 out of range"
    in the place of "bigint out of range";
  - `SmallintOutOfRange` is `I16OutOfRange`, its text "i16 out of range"
    in the place of "smallint out of range".

  A caller that showed these texts to its users now words the error
  itself, by the variant. The documentation of `TextError` no longer
  promises PostgreSQL's text either, though that text is as it was.
- `text::Length::BpcharChars` is `TrimmedChars`.
- `text::Piece::Rtrim`, `Ltrim` and `Btrim` are `TrimEnd`, `TrimStart`
  and `TrimBoth`. They cut spaces alone, the byte 0x20, where Rust's
  functions of like names cut any white space.
- `WordBlock::Datum { values, isnull }` is `WordBlock::Slots { values,
  nulls }`.
- Each item that several modules gave has one path:
  - `ArithOp` and `ArithmeticError` are in `ops`, and no longer in
    `int32`, `int64` and `smallint` too;
  - `CompareOp` is in `ops`, and no longer in `int32`, `int64` and
    `decimal` too;
  - `NullKeys` and `hash_combine` are in the new module `hash`, and no
    longer in `int32` and `int64`;
  - `murmurhash32` of `int32` and `int64` is `hash::fmix32`, the name
    its author gave it: it is the last step of MurmurHash3 and not that
    hash of 4 bytes.
- `text::compare` takes `TrailingSpaces::Compare` or `Ignore` in the
  place of its second `bool`, which was `bpchar`: `false` is `Compare`
  and `true` is `Ignore`.

### Removed

- `decimal::sum`, which was `decimal::sum_terms` over this adapter. A
  caller whose column is a `Source` alone writes it in its own code and
  passes `&SourceTerms(source)`:

  ```rust
  struct SourceTerms<'s, S>(&'s S);

  impl<S: Source> Terms for SourceTerms<'_, S> {
      #[inline(always)]
      fn term(&self, row: usize) -> Term {
          match self.0.get(row) {
              Arg::Null => Term::Null,
              Arg::Decimal(decimal) => Term::Decimal(decimal),
              _ => Term::Other,
          }
      }
  }
  ```
- The functions of one string, which were steps of the batch functions.
  A caller uses those, over a batch of one row if need be:
  - `text::char_count` is `lengths` of `Length::Chars`;
  - `text::bpchar_len`, a count of bytes, is `lengths` of
    `Length::TrimmedChars` with `Chars::Bytes`, whatever the encoding;
  - `text::char_offset` of `n` characters is the length that `pieces`
    gives for `Piece::Left`, with `n.clamp(0, i32::MAX.into()) as i32`:
    `n` was an `i64` and `Left` takes an `i32`, and `Left` of a negative
    `n` drops characters from the end;
  - `text::Piece::bounds` is `pieces`, which gives a start and a length
    where `bounds` gave a start and an end.
- `text::MAX_PIECES`: the text of `Like::parse` gives the number, 32,
  and its `None` tells that a pattern is not taken.

## 0.1.0

The first version on crates.io.

### Added

- Kernels over batches of rows kept by columns: integers of 2, 4 and
  8 bytes, sets of constants, counts, casts, decimals and strings,
  their filters, arithmetic, comparisons, hashes and aggregates.
- The columns a kernel reads, `ColumnView` and `ColumnReader`, the
  loop over a function of one row, and NEON and AVX2 where they pay.
