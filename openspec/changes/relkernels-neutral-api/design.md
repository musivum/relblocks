# Design

## Context

`relkernels` holds **kernels**, functions over a batch of rows kept by
columns. A program that uses the crate is its **host**. Two are known:
Tessera, batch execution for PostgreSQL, and a prototype for Tarantool,
a database whose SQL has no integers of 16 or 32 bits.

The kernels came out of Tessera, and some of their names are still
PostgreSQL's: `int4` is its name of an `i32`, `int8` and `bigint` of an
`i64`, `smallint` of an `i16`, `bpchar` of `char(n)`, a string whose
trailing spaces do not count, and a `Datum` is its word of 8 bytes that
holds a value of any type. The crate's page explains them, which a
reader needs only because the names are there.

A rename breaks every user, so the names waited for a version that
breaks the API, and with them all else that is better done in the same
break. This design lists both. The uses were counted in the main branch
of Tessera and in the prototype, the code of production apart from
tests and benchmarks.

## Goals / Non-Goals

**Goals:**

- No word of a database's types in the public API or in the texts of
  the errors of integers.
- One path for each item that `relkernels` defines.
- No public item that is only an inner step of another.
- The same machine code in the hosts' loops.

**Non-Goals:**

- The rules the kernels follow do not change. Where engines differ, a
  kernel keeps PostgreSQL's rule and its text says so, such as the last
  of equal decimals as an extreme.
- The error without `anyhow` is a break of its own, with other risks.

## Decisions

### The names

Each line gives the name as it was, and the name as it will be.

Casts and decimals:

- `cast::int4_to_int8`: `cast::i32_to_i64`
- `cast::int8_to_int4`: `cast::i64_to_i32`
- `decimal::to_int4`: `decimal::to_i32`
- `decimal::to_int8`: `decimal::to_i64`

Integers:

- the module `smallint`: `int16`, beside `int32` and `int64`
- `ArithmeticError::SmallintOutOfRange`: `I16OutOfRange`
- `ArithmeticError::IntegerOutOfRange`: `I32OutOfRange`
- `ArithmeticError::BigintOutOfRange`: `I64OutOfRange`
- `int32::murmurhash32`, `int64::murmurhash32`: `hash::fmix32`

Strings:

- `Length::BpcharChars`: `Length::TrimmedChars`
- `Piece::Ltrim`: `Piece::TrimStart`
- `Piece::Rtrim`: `Piece::TrimEnd`
- `Piece::Btrim`: `Piece::TrimBoth`

Columns:

- `WordBlock::Datum { values, isnull }`:
  `WordBlock::Slots { values, nulls }`

What is not plain from the lists:

- **`int16` reads and writes `i32`.** Its values are 16-bit integers
  kept sign-extended in an `i32`, as before, and the module's text says
  so first, with its one exception: adding 0 narrows any `i32`. The name
  tells the range of the results, as those of its neighbors do.
- **Modules keep `int32`, functions say `i32`.** `relkernels::i32` would
  hide the primitive type of that name from whoever imports the module.
- **`Slots`, not `Words`.** "Word" already names 64 rows of a mask, any
  8 bytes, and the part of a string it sorts by. A slot is the 8 bytes
  that hold one row's value, and `nulls` is what `relhash` calls the
  flags beside such values.
- **`fmix32` is the name its author gave it.** The function is the last
  step of MurmurHash3, its 32-bit finalizer, and not that hash of 4
  bytes: for the key 1 the finalizer gives 0x514e28b7, and the whole
  hash with a seed of 0 gives 0xfbf1402a. The text of `murmurhash32`
  says so already, while its name promises the second.
- **The trims cut spaces, byte 0x20, alone.** Rust's own `trim_start`
  cuts any white space, so the text of each variant says what it cuts.
  `TrimmedChars` counts the characters before the trailing spaces; its
  text says that spaces at the start count.

Kept, because other engines and libraries use the same words:
`hash_combine`, `Length::Octets` after SQL's `octet_length`, `Like`, and
the names of SQL's functions in `Piece::Substring`, `Left` and `Right`.

### The texts of the errors

Was: "integer out of range", "bigint out of range", "smallint out of
range". Will be: "i32 out of range", "i64 out of range", "i16 out of
range". "division by zero" and the text of a substring of negative
length stay: they name no type. The documentation of `ArithmeticError`
and `TextError` stops promising PostgreSQL's texts, and the changelog
says so.

A host tells its users of an error by the variant, with the words they
know. Tessera passes the crate's text on today, next to an SQLSTATE
that it chooses by the variant, and the two agree with PostgreSQL. It
will choose the text there too, where it still holds the variant: the
SQLSTATE alone does not tell the width. That part needs nothing of this
change, so it is merged in Tessera first, over the version 0.1.0: then
no state of its main branch shows a user a text that is not
PostgreSQL's. Its suites compare the texts with the core's.

### One path for each item

Was: `ArithOp` and `ArithmeticError` in `ops`, `int32`, `int64` and
`smallint`; `CompareOp` in `ops`, `int32`, `int64` and `decimal`;
`NullKeys`, `hash_combine` and `murmurhash32` in `int32` and `int64`.
Hosts take them by any of the paths, and a reader of two files cannot
see that the types are one.

Will be: `ArithOp`, `ArithmeticError` and `CompareOp` in `ops` alone,
and `NullKeys`, `hash_combine` and `fmix32` in a new module `hash`. That
module holds what the key hashes of both widths share, as `ops` holds
what their operations share; `int32` would be a wrong home for what
`int64` uses. `int64::fold`, which makes 32 bits of a key of 64, stays
where it is, since only that width has it. The masks of rows stay at
the crate's root beside their home in `relhash`, so that a host of
`relkernels` alone names one crate.

### What leaves the public API

- **`decimal::sum`** is `decimal::sum_terms` over a small adapter from
  `Source` to `Terms`. Both hosts give their columns as `Terms` already
  and call `sum_terms`. The changelog shows the adapter, which goes with
  the function, for a host that has only a `Source`.
- **`text::char_count`, `text::char_offset`, `text::bpchar_len` and
  `Piece::bounds`** work on one string, as steps of `lengths`, `pieces`
  and `compare`. No host calls them. They stay inside the crate, and
  `bpchar_len` becomes `trimmed_len` there. The rules that
  `Piece::bounds` states move into the text of `pieces`.
- **`text::MAX_PIECES`** is 32, the most pieces of a LIKE pattern. The
  text of `Like::parse` will give the number, with what counts as a
  piece; a caller learns from its `None` that a pattern is not taken.

The tests of the crate that call these go through the batch functions,
or compare with a model of their own.

Some items stay though no host calls them: `hash_combine`, `fmix32`,
`int64::fold`, `text::sort_word`, `text::order_by_word` and
`set::KeySet::contains`. The first three are the hash of a key, step by
step, which a host needs when it hashes a key by itself and must meet
the batch's hashes. `sort_word` is one row's answer of `sort_words`, and
`order_by_word` the whole order those words begin, which a sort needs
for two equal ones. `contains` is the plain question to a set.

### The comparison of strings

Was: `compare(equal: bool, bpchar: bool, left, right, rows, rest)`.
Will be: `compare(equal: bool, spaces: TrailingSpaces, left, right,
rows, rest)`, where `TrailingSpaces` is `Compare` or `Ignore`. One enum
is enough for a swapped pair to fail to compile. `equal` stays a `bool`,
as `negate` of `like` is. Refused: `Count` in the place of `Compare`,
which reads as counting the spaces.

### The check of names

`check-specs.sh` searches the three listings of the public API, which
show the names of parameters too, and fails on a match. It looks for
parts of names, in any case, so that it finds `int4_to_int8` and
`BigintOutOfRange`:

```text
(^|[^a-z])(int[248]|float[48])([^0-9]|$)
smallint|bigint|bpchar|varchar|bytea([^r]|$)|timestamptz|datum|integeroutof
```

Today these find 34 lines of `relkernels` and none of the other two
crates. `int16`, `int32`, `int64`, `uint8` and `ByteArray` are no
matches. Words that many databases and languages share, such as text,
decimal and integer, are allowed: `decimal::Term::Integer` is a whole
number too long for a `Decimal`. The list holds the words this family of
code is likely to bring, and the review looks for the others. The check
reads files that are there and needs no build. It cannot see a text of
an error; the test of the second scenario holds those.

### Private names

The private functions and the tests use the same words, such as
`min_datum64`, `bpchar_equals_trimmed` and tests that end in `_int4`.
They change in commits of their own, so that a reader of a commit of
the public API sees nothing else. The scenarios of the spec that name
such tests change their names in the same commits.

What names a public item that changes moves with it, in its own commit:
the code, the examples in the documentation, the links, the tests that
call it, and the paths that the spec and the design of `relkernels`
give.

The patterns of `.cargo/mutants.toml` and `.cargo/mutants-avx2.toml`
name functions and lines, so almost every commit here moves some. A
pattern that no longer matches fails nothing by itself: the mutant meant
to be left out runs, or one meant to run is left out. So each commit
compares what every pattern matches before and after it, in the list of
`cargo mutants --no-config --list --line-col true`, which leaves nothing
out.

## Measurement plan

The change may not make a host's loop longer. The contract asks for the
comparison of a host's machine code, by "The machine code of a host" in
`CONTRIBUTING.md`. That procedure takes one revision of Tessera for both
sides, and none builds over both APIs. So this comparison is an
exception: the base is Tessera's main branch over this repository's, and
the candidate is its branch of the renames over this change.

The tool as it is cannot make it, for two reasons. It refuses two sides
whose benchmark programs differ, and the renames change eleven of their
files. And it pairs functions by name, while the body of a function
names the functions it calls, so each caller of a renamed one would show
as changed. Tessera's tool therefore gets an option first, `--renamed
OLD=NEW`, next to `--same-crate FROM=TO`, which renames a crate in the
same way: it reads the old name as the new one in the base's listing,
and lets the benchmark programs differ, in a run of the counters too.
The candidate's listing keeps its names: with both sides renamed, a call
that went from one function to another would compare as the same. The
branch keeps the list of pairs, the private names among them, and the
run's report holds it. "The machine code of a host" gets a paragraph on
such a change, so that the next one is no exception.

The measured revision of Tessera's branch is the commit with the new
names and without the patch: the tool puts the crates of each side in
by itself, and refuses sides whose manifests differ.

The runs: one without `--bench`; one for each program that it skips,
`sort`, `table_passes` and `count_filters`; and `--module kernels` and
`--module parquet`, the two modules that link `relkernels`. They are
made over the whole change but its version, since the tool refuses a
version that Tessera's manifest does not take. The threshold: every loop
has at most the instructions it had, and no function is left without its
pair. The report showed eight loops of a function at most; the same
change of the tool makes it list all of them, and mark each function
with a longer one. A loop that is longer is explained with the runs of
the counters, as the contract asks, or the commit that made it so is
changed. Nothing is timed.

## What we do not do

- **One module for `i32` and `i64`** in place of two with nine functions
  of the same names. The drivers inside are generic already, but the
  trait they are generic over speaks of private types, the vector sets
  and the operands of a whole word. Made public, it would show them in
  every signature, or need a hidden method for each function. A host's
  entry points stay one for each width either way. It can be weighed
  again with the next break.
- **One way to pass a mask of rows.** Of the functions that stay, 20
  take a `RowMaskView` by reference, 11 by value and one an optional
  one. Making them alike gains consistency and costs a host a change in
  each call of the form that goes, and a review of its loops. It waits
  for the error without `anyhow`, which changes those signatures anyway.
- **Aliases of the old names, deprecated.** The crate is a few days old
  and its known users are two. Aliases would keep the words this change
  removes, and `WordBlock::Datum`, a variant with fields, cannot have
  one.
- **The names of the tests of `relhash`**, such as `ONE_INT4`. Its API
  has no such word.

## Risks / Trade-offs

- [A user of 0.1.0 has to edit its code] → the changelog gives the lists
  above, old name and new; the compiler finds every place but the texts
  of the errors, which the changelog names first.
- [A text of an error changes for the users of a host unseen] → Tessera
  gives its own texts before it takes the version, and its suites hold
  them.
- [A new name reads as more than it is, such as `int16` or `TrimStart`]
  → the text of each says its storage or its bytes in the first
  sentence.

## Steps

1. Tessera's texts of errors and the option of its tool, which need
   nothing of this change.
2. The public names, one family a commit: casts and decimals, integers
   and their errors, strings, columns.
3. The paths and the module `hash`.
4. What leaves, and the enum of `compare`.
5. The check of names, the crate's page and `CONTRIBUTING.md`.
6. The private names and the names of the tests.
7. Tessera's branch over the change, its suites and its machine code.
8. The version 0.2.0, whose commit then goes before the others of the
   branch: CI compares the API with crates.io by the version, so each
   commit passes that check too.
9. The close. The release comes after it, and then Tessera's branch
   drops its patch, takes the release, runs its suites again and is
   merged, as "A change with its host" in `CONTRIBUTING.md` says.

## Files

- `crates/relkernels/src/cast.rs`, `crates/relkernels/src/count.rs`,
  `crates/relkernels/src/decimal.rs`, `crates/relkernels/src/lib.rs`,
  `crates/relkernels/src/ops.rs`, `crates/relkernels/src/reader.rs`,
  `crates/relkernels/src/set.rs`, `crates/relkernels/src/text.rs`,
  `crates/relkernels/src/int32/`, `crates/relkernels/src/int64/`: the
  names, the paths and what leaves.
- `crates/relkernels/src/smallint.rs`, which becomes
  `crates/relkernels/src/int16.rs`, and its tests likewise.
- `crates/relkernels/src/hash.rs`: the new module.
- `crates/relkernels/src/int/`, `crates/relkernels/src/simd/`,
  `crates/relkernels/tests/`: the private names and the tests.
- `crates/relkernels/README.md`, `CONTRIBUTING.md`: the texts that
  explain the old names go.
- `crates/relkernels/CHANGELOG.md`: every name, path and text, old and
  new, and what to do for what left.
- `.github/scripts/check-specs.sh`, `.cargo/mutants.toml`,
  `.cargo/mutants-avx2.toml`: the check and the patterns.
- `openspec/specs/relkernels/spec.md`,
  `openspec/specs/relkernels/design.md`,
  `openspec/specs/relkernels/public-api.txt`, `openspec/roadmap.md`: the
  paths, the names and the listing.
- `crates/relkernels/Cargo.toml`, `Cargo.lock`, `README.md`: the
  version.

## Tests

- `cargo test --locked -p relkernels`: the same tests over the new
  names. One of them, in `crates/relkernels/tests/source.rs`, holds the
  texts of the errors already.
- CI's job "relkernels alone": the diff of the public API, and its
  documentation with every warning an error.
- CI's job "Versions against crates.io": 0.2.0 is enough for the break.
- `.github/scripts/check-specs.sh`: the check of names.
- The suites of Tessera over the branch, with its texts of errors, and
  a test there that each of the two `bool`s of its C function for
  `compare` reaches its own parameter.
