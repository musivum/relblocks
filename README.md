# relblocks

Parts of a batch executor for any database, in Rust. A batch executor
runs a query over groups of rows kept by columns, rather than a row at
a time; these crates are the parts of one that depend neither on the
database around them nor on its types. Each is released on crates.io on
its own.

```
   relspill        relkernels
       \               /
        +---- relhash -+
```

- [`relhash`](crates/relhash): a hash table for the joins and the
  groupings, in memory its caller gives, that one process or several
  over shared memory can use, and that gives an error, never a crash,
  for bytes that are not a table.
- [`relspill`](crates/relspill): what a join, a grouping or a sort
  decides and writes when it outgrows its memory and spills to
  temporary files: the plan of each level, the bytes of the files and
  their checks when they come back. It reads and writes no file
  itself: its caller does.
- [`relkernels`](crates/relkernels): the inner loops over a batch of
  rows: integers, sets of constants, counts, casts, decimals and
  strings, with NEON and AVX2 where they pay.

`relspill` and `relkernels` build on `relhash` and name its types.

## Words and types

A database keeps its values in forms of its own; the crates take them as
words of bytes and primitive types of Rust, and the database says which
of its types is which.

- `relhash` and `relspill` know no type. A value is a word of 8 bytes
  with a bit for NULL. For what a word does not hold, such as a string,
  a word stands: in a table it is a number the caller gives and keeps
  the bytes for, and in a spill the place of the bytes, which `relspill`
  copies as they are.
- `relkernels` computes, so it knows the primitive types: the signed
  integers `i32` and `i64`; integers of 16 bits, sign-extended into an
  `i32`; decimals of at most 18 digits, an `i64` and a scale; and
  strings, bytes in UTF-8 or in an encoding of one byte a character. A
  date, a timestamp or a boolean goes as the integer that keeps it.
  There are no kernels of unsigned integers or of floats.
- The rows of a batch are chosen by masks of `u64`, a bit a row.

Each crate's page lists what it does with each type.

## Using them

A project takes the crates from crates.io:

```toml
[dependencies]
relhash = "0.1"
relspill = "0.2"
relkernels = "0.2"
```

Each crate's page on crates.io and docs.rs is its guide: what each
item is for, what it takes and gives, who owns what, its errors, and
examples. `openspec/specs/<crate>/` says what each crate promises and
how it is built.

## Versions

Each crate has a version of its own and follows SemVer: before 1.0 a
break raises the second number, any other change the third. A type of
one version of `relhash` is not that of another, so a break of
`relhash` is released with a new second number of the other two.

A host, the program that uses a crate, may mirror in its own code a
layout that the crate's documentation publishes, as a C header may
mirror the words of a spill's state and the offsets of a block. A change
of such a layout is a break, as a change of the API is.

## History

The crates come from the repository of
[Tessera](https://github.com/musivum/tessera), batch execution for
PostgreSQL, and this one keeps the history of their code and specs. The
commits before b7fd3aa, which made this repository a workspace of its
own, build only there, and the hashes their messages cite are that
repository's.

## Contributing

[CONTRIBUTING.md](CONTRIBUTING.md) holds the setup, the checks to run
and the rules of work, for people and coding agents alike.

## License

BSD-2-Clause: see [LICENSE](LICENSE).
