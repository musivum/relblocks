# Proposal

## Why

The crates of this repository are parts for the batch executor of any
database. The texts of `relkernels` name Rust's types now, but its
public API still speaks PostgreSQL: `cast::int4_to_int8`, the module
`smallint`, `text::bpchar_len`, the errors "bigint out of range". A
host with one integer type has to learn what a `bpchar` is, and its
users would read of a `bigint` it does not have. These names stayed
until a version that breaks the API. This change makes that version, and
puts into it every name and path that should change, so that users learn
new ones once.

The same break can make the API smaller. Of the 317 lines of its
listing, 59 show an item a second, third or fourth time under another
path, such as `CompareOp` in `ops`, `int32`, `int64` and `decimal`.
Another 6 show inner steps and a wrapper that neither of the two known
hosts calls. And `text::compare` takes two `bool`s side by side: a call
that swaps them compiles, and answers wrongly.

## What Changes

- **BREAKING** `relkernels`: the names and the texts of errors that come
  from PostgreSQL's types become those of Rust's types or of what the
  item does. The design lists them.
- **BREAKING** `relkernels`: the texts of `ArithmeticError` and
  `TextError` are no longer promised to be PostgreSQL's.
- **BREAKING** `relkernels`: an item has one path. The operations and
  the error of integers stay in `ops`; what the key hashes of both
  widths share moves into a module of its own, `hash`.
- **BREAKING** `relkernels`: `decimal::sum`, `text::char_count`,
  `text::char_offset`, `text::bpchar_len`, `text::MAX_PIECES` and
  `text::Piece::bounds` leave the public API.
- **BREAKING** `relkernels`: `text::compare` takes an enum in place of
  its second `bool`.
- A check in `check-specs.sh` refuses a word of a database's types in
  the listing of the public API of any crate, as `CONTRIBUTING.md` asks
  of all three.
- The private names and the names of the tests of `relkernels` follow in
  commits of their own.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `relkernels`: a promise of its names and of the texts of its errors.

## Impact

- Code: `crates/relkernels/`, `.cargo/mutants.toml` and
  `.cargo/mutants-avx2.toml`, whose patterns name functions and lines,
  `.github/scripts/check-specs.sh`, and the spec, the design and the
  listing of the API in `openspec/specs/relkernels/`.
- The version of `relkernels` becomes 0.2.0. `relhash` and `relspill`
  keep their API: `relspill` does not use `relkernels`.
- This change is measured, released and taken by Tessera before the
  other proposed break, of `relspill`: the tool that compares machine
  code builds over all three crates of a checkout, and refuses a version
  that Tessera's main branch does not take yet.
- Tessera, a host in PostgreSQL, renames its uses, and its functions in
  C keep their names. Its users must go on reading PostgreSQL's texts,
  which it takes from the crate today: it gives them itself before it
  takes the new version. Its tool that compares machine code learns to
  match renamed functions.
- The other known host, a prototype for Tarantool, uses none of the
  renamed or removed items but `text::compare`, in one call. It takes
  the crates from a fixed commit of Tessera's old tree, so nothing
  changes for it until it moves to the published crates.
