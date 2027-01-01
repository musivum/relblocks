# relkernels: how it is built

A **batch** is a group of rows kept by columns. A **kernel** is a
function over a batch: it filters, adds, compares or sums a column. A
**word** is 64 rows of a batch, and a **mask** has a bit a row: which
rows are selected, which are not NULL. The crate `relkernels` holds the
kernels that more than one SQL engine can use: integers, sets of
constants, counts, casts, decimals and strings.

The crate's page ([README](../../../crates/relkernels/README.md)) shows
it at work, and the text of each item holds its rules and limits. The
spec says what the crate promises ([spec.md](spec.md)), and the contract
what its code must keep ([contract.md](contract.md)). This page says how
the crate is built and why. How a word is taken whole by vector code is
told where the code is, in `crates/relkernels/src/simd/mod.rs`.

## The problem

Most kernels of a batch executor follow the rules of any SQL engine, yet
an engine's own code ties them to its formats: the bytes of its decimal,
the records of its hash table, its error codes. Another engine then
takes them with all of that, or writes them again.

## Goals and what they cost

- **Any engine takes the crate as it is.** It works on primitive types
  of Rust, and knows no storage format, no record and no error code of
  an engine. The cost: what an engine adds to a kernel lives with the
  engine, and some values pass a border of crates on their way.
- **One copy of each kernel.** Every engine uses the same functions,
  with no second set to keep in step. The cost: a change one engine asks
  for is judged by the loops of the others too.
- **No cost to a host.** A hot loop compiles as it would inside the
  engine that calls it, its **host**. The cost: the crate's API has the
  shape that hot loops need, not one drawn for a newcomer.

## The whole

```
                         a host: an SQL engine
   its columns and scalars   its decimals' bytes   its error codes
   its records' states       its floats, its calendar
                                   |
                                   |  i32, i64, decimals, &[u8],
                                   |  masks of rows
                                   |
                              relkernels
        ColumnReader, int, set, count, cast, decimal, text, simd
                                   |
                      relhash (masks), memchr, anyhow
```

It is one crate, not one for integers, one for decimals and one for
strings: they share the columns and the loops, and `memchr` is all that
a user of fewer would save.

## What is here and what is not

The line between the crate and an engine: arithmetic over values is
here, and how an engine stores a value, keeps it in a record or reports
its error is not. Where that line needs a choice:

- **`int16` is here**, though its error for a result past 16 bits is
  PostgreSQL's rule, where another engine may widen the result:
  elsewhere it would need the private generic kernels of `int/` made
  public.
- **Floats and the calendar are not**: their errors and their rules
  differ from engine to engine. A host runs its own functions through
  the crate's loop `source::map_rows`, which is public for such
  functions of one row. Its results are `Copy`: after a failed row
  nothing tells which results of its word were written, so a result that
  owns memory would leak.
- **The bytes of a stored decimal are not.** `decimal` computes with an
  `i64` and a scale; a host reads and writes its own bytes of a decimal.
  Its reader may make a decimal through `Decimal::trusted`, for a value
  and a scale it has checked: safe code, which checks them in a build
  with debug assertions and says that a wrong value makes wrong answers.
  Refused: `Decimal::new` alone, which checks twice and made nine
  functions of a host longer.
- **The states a record keeps are not**: the words in which a record of
  a host's hash table holds a sum or an extreme. `Sum`, the running sum
  of a column, is here. The loop over words that both need, eight lines,
  is private, and a host copies it for the one function it needs it in,
  that merges such states: written out there, without the loop, it
  compiled an instruction longer.
- **Error codes are not.** The crate's errors are types with a text; a
  host gives each its code.
- **A result that follows PostgreSQL where engines differ is here**,
  such as the last of equal decimals as an extreme. Its text says so, so
  that another engine sees it before it calls.

## The caller's columns

A kernel of integers reads a column through
[`ColumnReader`](../../../crates/relkernels/src/reader.rs), which the
caller implements over its own storage. One value a row is enough; a
column that keeps a word of values in an array hands it over whole, and
vector code can take it, where the machine has it and enough rows of the
word are selected. Decimals and strings come through small traits of
their own. A row the crate does not take, such as a string the caller
cannot give in place, is left to the caller: most calls set its bit in a
mask of such rows, and `decimal::read` leaves it out of the mask of rows
it took. So a new form of a column is the caller's code, and no kernel
changes.

The sources of decimals and of strings have no count of rows to check:
the crate does not promise to notice a source that is too short.

## What a call leaves in its outputs

- **The slot of a NULL row holds no value to read.** The kernels of
  whole words leave some of them unwritten, so a host that hands such a
  buffer to the next kernel as whole blocks must have initialized it, as
  by zeroing it once when it is allocated. Refused: a zero written by
  the kernel. On an Apple M5 Pro, over 1024 rows, a word of zeros ahead
  of the lanes done one by one, for `*`, `/` and `%` of `i64` and `/`
  and `%` of `i32`, cost nothing without NULLs, but took a column of
  NULLs alone from 0.25 to 0.5 cycles a row, and one half of NULLs with
  a tenth of its rows selected from 0.4 to 0.6. Writing the NULL rows
  alone cost such a column of NULLs six times its cycles.
- **The hashes a call takes are initialized**, as a Rust slice of them
  asks: to any contents for the first key, and to the hashes of the keys
  before it for a further one.
- **After an error the results are the caller's to discard**, but for a
  call refused for its counts of rows, which changes nothing.

## The names

Every database has words of its own for the same types: an `i64` is an
`int8` in one, a `bigint` in another. A name of the crate takes none of
them. It says Rust's type, the width, or what the item does, and the
private names follow the same rule.

- **Functions say `i32`, modules `int32`**, so that a reader of a path
  sees whether it names the module or Rust's type.
- **`int16` reads and writes `i32`.** Its values are 16-bit integers
  kept in an `i32` with their sign. The name tells the range of what its
  arithmetic gives; what it takes is in the module's text.
- **A slot is 8 bytes that hold one row's value** (`WordBlock::Slots`).
  "Word" is taken: it names 64 rows of a mask, any 8 bytes, and the part
  of a string it sorts by.
- **`fmix32` is the name its author gave it.** It is the last step of
  MurmurHash3, and not that hash of 4 bytes, which gives other values.
- **`TrailingSpaces` says whether they count in a comparison.** It was
  a `bool` beside another, and a swapped pair compiled.
- **Words that many engines and libraries share stay**: text, decimal
  and integer, as in `decimal::Term::Integer`, `hash_combine`, `Octets`,
  `Like`, and SQL's functions `Substring`, `Left` and `Right`.

An error of a result out of range names Rust's type too. A host tells
its users of it by the variant, in the words they know.

Each item that the crate defines has one path, so that a reader of two
files of a host sees that they use one type: the operations and the
error of integers are in `ops`, and what the key hashes of both widths
share in `hash`. The masks of rows are `relhash`'s, and are at this
crate's root too, so that a host of `relkernels` alone names one crate.

A function that is only a step of another is private. Some functions of
one value are public, since a host needs them beside the batch's:

- `fmix32`, `hash_combine` and `int64::fold` are the hash of a key, step
  by step, for a host that hashes a key by itself and must meet the
  hashes of a batch.
- `text::sort_word` is one row's word of `sort_words`, and
  `text::order_by_word` the whole order that those words begin, which a
  sort needs for two equal ones.
- `KeySet::contains` is the plain question to a set.

`.github/scripts/check-specs.sh` searches the listing of the public API
for a database's names of types. Its list has the ones that this kind of
code is likely to bring, and a review looks for others. It cannot see
the text of an error: a test holds those.

## What we decided not to do

- **Aliases of the names that a version changes.** They would keep the
  words that left, and a variant with fields cannot have one. The
  changelog gives each old name beside its new one.
- **One module for `i32` and `i64`** in place of two with functions of
  the same names. The drivers inside are generic over the width already,
  but their trait holds the vector code and the operands of a whole
  word, and two modules let it stay private. A host's entry points stay
  one for each width either way.
- **One way to pass a mask of rows.** Some functions take a
  `RowMaskView` by reference and some by value. One way would be
  plainer, but each call of the other form would change in every host,
  with a review of its loops, for no other gain.
- **A copy of the strategies of the tests.** The tests draw values and
  masks from `edgecases`, a git dev-dependency from `musivum/testkit`,
  which packing leaves out: the packed crate builds alone, and its
  tests run in the repository. They use nearly all of its 236 lines,
  and two copies of a strategy would drift apart.
- **Measured bounds in the public API.** The bounds between whole
  words and rows, such as the most keys a word of a set compares all,
  are measured on two machines and move with each new measurement. They
  stay inside the crate, hidden where a trait must carry them, so that
  a new measurement is never a break of the API.

## Files

- **`crates/relkernels/Cargo.toml`**, **`crates/relkernels/README.md`**:
  the crate, and its page with an example.
- **`crates/relkernels/src/lib.rs`**: the crate's root, the rules of
  masks and errors, the bound of whole words.
- **`crates/relkernels/src/column.rs`**,
  **`crates/relkernels/src/reader.rs`**: the columns a kernel reads.
- **`crates/relkernels/src/int/`**, **`crates/relkernels/src/int32/`**,
  **`crates/relkernels/src/int64/`**,
  **`crates/relkernels/src/int16.rs`**,
  **`crates/relkernels/src/ops.rs`**,
  **`crates/relkernels/src/hash.rs`**: the integers, their drivers
  shared by the widths, their operations and errors, and what the key
  hashes of both widths share.
- **`crates/relkernels/src/set.rs`**,
  **`crates/relkernels/src/count.rs`**,
  **`crates/relkernels/src/cast.rs`**: the sets, the count, the casts.
- **`crates/relkernels/src/decimal.rs`**,
  **`crates/relkernels/src/text.rs`**: decimals and strings.
- **`crates/relkernels/src/source.rs`**: the loop over a function of one
  row.
- **`crates/relkernels/src/simd/`**: the vector code, NEON and AVX2.
- **`openspec/specs/relkernels/public-api.txt`**: the snapshot of the
  public API, which CI compares.

## Tests

- `crates/relkernels/tests/`: the kernels through the public API,
  against a model of one row at a time, over columns with whole words
  and without.
- The tests beside the modules of `simd`, `set` and the others: the
  private loops, on the machine's vector code.
- `crates/relkernels/src/reader/proofs.rs`,
  `crates/relkernels/src/decimal/proofs.rs`,
  `crates/relkernels/src/int32/divisor/proofs.rs`,
  `crates/relkernels/src/int64/divisor/proofs.rs`,
  `crates/relkernels/src/text/proofs.rs`: the proofs by Kani, a model
  checker.
- CI's job "relkernels alone": the crate's tests as the only package,
  its documentation, its packing, its dependencies and its public API.
- The review of a host's machine code through the crate, which the
  contract's rule "No cost to a host" asks for, by the procedure of
  `CONTRIBUTING.md`.
