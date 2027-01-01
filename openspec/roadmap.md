# Roadmap

The queue of work: what is not built yet, in the order it is taken. An
entry is one piece of future work. When it is taken up it becomes a
change (`openspec new change <name>`, the entry's name), and when the
change is closed the entry leaves this file; what the change leaves
undone comes back here as a new entry. What the crates promise is in
`openspec/specs/`.

## The queue

### relhash-counts-boundary

The boundary of `relhash` past its tables. Opened when the filters of
counts crossed it beside the forecast of `relhash`'s contract; the calls
in pieces are past that forecast too.

- **What:** Find whether the crate still holds one part: its tables,
  their Bloom filter and marks are keyed by the records of a table; the
  filters of counts take any caller's hashes and no table. Split them
  where they share nothing but the crate's masks of rows, its errors and
  its prefetch, before the next change of either adds to it. Weigh with
  it whether each walk of a table needs both a call that runs to the end
  and one in pieces, and whether `TableMut::each_payload`, which no
  known host calls, stays public.
- **Why:** The rules of contracts: a change that touches a part its
  forecast did not name opens an entry for simplifying that part,
  naming the boundary it crossed.
- **Known:** The forecast named a hint, keys of more kinds and the
  removal of records; the filters of counts are a module of their own,
  `table::counts`, whose public API grew by six calls, three constants
  and a rule of its errors. They share with the table the masks of rows,
  the asks of memory and the crate's errors, and with the Bloom filter
  the idea and the proofs. The forecast now names wider counters. The
  calls in pieces, a module of their own, `table::pass`, and a scan that
  stops at the end of a chunk, grew the public API by five calls, their
  cursor, two constants and a rule of its errors. They walk a table, so
  they do not ask for a split, but each such walk now has two public
  calls. The forecast now names them too.
- **Depends on:** nothing.
- **Capabilities:** relhash
- **Size:** small.

### relkernels-for-tarantool

What the crate `relkernels` lacks for Tarantool.

- **What:** Four additions, of which the prototype of batch execution in
  the SQL of Tarantool, a database in C, says which it wants:
  - An error in one word without memory, as `relhash`'s, in place of
    `anyhow`.
  - A public loop for a function of one row whose errors are not
    `anyhow`'s, and one that keeps the rows a function accepts.
  - The first among equal decimals as an extreme. Tarantool keeps the
    first, PostgreSQL the last.
  - A sum of `i64` over a column of integers; a caller goes through
    `decimal::sum_terms` today.
- **Why:** Each is a gain for some hosts alone, so none was made before
  one asked.
- **Known:** The error reaches the signatures of `ColumnReader`, and so
  every reader a host has written, and what a host does with an error of
  its own kind: a break of the API. The tool that compares a host's
  machine code refuses two revisions whose manifests differ, so `anyhow`
  leaves the manifest in a commit of its own. `source::map_rows` is
  public and returns an `anyhow` error; with an error of the crate it
  needs two types, the function's and the call's, since functions of a
  host return errors of their own. That break changes the signatures of
  the functions anyway, so two other changes of the API are weighed with
  it, which the crate's design refuses for now: one way to pass a mask
  of rows, and one module for `i32` and `i64`. The contract's rule that
  a change costs a host nothing holds for each.
- **Depends on:** the prototype in Tarantool, outside this repository.
- **Capabilities:** relkernels
- **Size:** small each; the error is the largest.

## Not placed: the maintainer decides

Findings of closed changes without a decision. Each becomes an entry,
joins one, or is dropped.

- **What Kani does not reach in `relkernels`** (2026-11-03). On Kani
  0.68 and CBMC 6.11 `Decimal::round` at scales 3 and 9 did not finish
  in 300 s; the tests keep them. Suggested: try them again on a later
  Kani or with a bit-vector solver such as bitwuzla.
- **Two rules of the bits a grouping's level below takes.**
  `group::Group` splits a partition into a level below only when the
  plan's `deeper` says a level of the shape's least partitions fits in
  the bits left and `shared_spill::splits` finds two bits left. At a
  least of 4 partitions the two agree; at 8 the plan's is the stricter.
  Suggested: one rule, the plan's, with the split's check of bits kept
  for a join, which plans no shape; a change of the crate.
- **The append of rows by partition reads each row's chunk again.**
  `append_partitioned` reads the header of a row's chunk, checks its
  magic and its width, for every row: at 4 words a row takes 249
  instructions against 170 of a plain loop of the same lanes, and some
  140 of them do not depend on the words. Suggested: keep the shape of
  each partition's chunk for a batch, or drop.
- **The filter of keys met twice asks memory for one line of its two.**
  A unit is two blocks of 64 bytes; the asks of a batch fetch the line
  of the first block. An add of a hash already met reads the first and
  writes the second, and a probe reads the second first, which was not
  asked for, on a machine whose lines are 64 bytes. On the M5 Pro, whose
  lines are 128 bytes, the two blocks of a unit share a line where the
  filter is aligned to 128. In query 33 of ClickBench the probe took a
  fifth of the time. Suggested: count the probe with both lines asked,
  or the filter aligned to 128, on the Intel Mac and the M5 Pro.
- **The multiply of 16-bit integers checks the 32-bit overflow too**
  (2026-11-02). The vector multiply of `i16` checks that the `i32`
  product did not overflow and that it fits 16 bits; the product of two
  integers of 16 bits cannot overflow an `i32`, so the first check is
  spent. A row of a dense column times a constant takes 9.8 instructions
  so, against 5.0 as `i32`. Suggested: drop the check where both
  operands fit 16 bits, which the call asks of its caller, or leave it.
- **The exclusions of mutants by line go stale unseen** (the move of the
  crates, 2026-12-21). Twenty-two patterns of `.cargo/mutants.toml` and
  `.cargo/mutants-avx2.toml` name mutants by their line, and the lines
  had moved since they were written. Thirteen matched no mutant, so the
  mutants they meant ran and survived. Nine matched only some of theirs,
  or others on the lines they slid to, and thirteen mutants that no
  pattern meant were never judged. The patterns were set right by
  mapping each line from the commit that wrote it. A reason goes stale
  too: a check of the row counts put between the two `&&` of the int
  aggregates' guard made their mutants seen by the tests, and a pattern
  named by a function alone, `sum_terms`, also took relkernels' function
  of that name, whose mutant the tests catch; both were set right in
  the move. Suggested: a check in CI that every pattern matches at least
  one mutant, which finds the first kind; or a test that marks the code
  a pattern means, in place of its line, which finds all three.
