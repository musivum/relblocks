# Roadmap

The queue of work: what is not built yet, in the order it is taken. An
entry is one piece of future work. When it is taken up it becomes a
change (`openspec new change <name>`, the entry's name), and when the
change is closed the entry leaves this file; what the change leaves
undone comes back here as a new entry. What the crates promise is in
`openspec/specs/`.

## The queue

### relspill-sort-partial-pass

A pass of an external sort that rewrites only what it must. From a
reading of `pg_parallel_bulkload` on 2027-01-02, a parallel loader that
merges its smallest runs early. The maintainer placed it first, after
the release of `relspill` 0.2.0, which leaves the decisions of a spill
to the crate's machines alone.

- **What:** When a sort has more runs than one merge reads, `sort::Runs`
  merges every run of the pass but a last one left alone. Let it merge
  only as many as bring the count down to what the last merge reads, and
  keep the others by `Action::Keep`. Of `N` runs and a merge of `F`,
  with `N` below `2 F`, that is one merge of `N - F + 1` runs.
- **Why:** Runs of one size, an `F` of 64 and all runs of the input in
  one set are assumed. All the bytes the sort writes, its runs and its
  pass together, are then fewer by 48 per cent at 65 runs, 33 at 96, 25
  at 127 and 12 at 256, and the most it holds on disk at once falls as
  much. Computed, not measured.
- **Known:**
  - The last merge reads more runs, and so does each rescan, which
    repeats it. By the logarithm of the runs, the merges take 9.0
    comparisons a row against 7.0 at 127 runs, but 6.0 against 6.9 at
    65. So cycles are counted at several counts of runs, and where a
    pass costs less than the comparisons the old way may stay.
  - A sort read backward merges into one run after the pass. It would
    write 32 per cent fewer bytes at 65 runs and 17 at 127, but hold
    more on disk, 318 runs' bytes against 254 at 127, since a set's file
    goes only once all its runs are read. Measure its disk, or leave it
    as it is.
  - The actions and their fields stay, so a host that takes `Merge` and
    `Keep` in any order needs no change; tests that name the actions of
    a pass do, in the crate and in its hosts.
  - The machine does not know the runs' sizes. Those of the input are
    near one another while the limit stays, and the last is often
    smaller, so the last ones are merged.
  - `F` follows from the limit, the bytes of a row, the rows of a batch
    and the host's most; for narrow rows it is 64 at 4 MiB and 128 at 64
    MiB where the host allows as many, so small limits gain first.
- **Depends on:** the release of `relspill` 0.2.0.
- **Capabilities:** relspill
- **Size:** small, with a measurement plan in a host.

### relspill-sort-runs-in-order

Runs of a sort that follow one another, read as one. From the same
reading, to be taken once a count shows the gain.

- **What:** When the first row of a new run is not less than the last
  row of the run before it, the two are one longer run. The host compares
  the two rows once it sorted the new one, and the machine then counts
  no new run.
- **Why:** Input that lies in order, such as events by their time, needs
  no merge at all: one run is read by its blocks, and no pass comes
  before.
- **Known:** Today `Action::Run` gives a run its place and counts it
  before the host sorts it, and may start a new set for it. So the place
  has to wait for the comparison: the machine asks for the sort, hears
  whether the run follows, and only then says where the rows go, the
  last run of the input too. That breaks the public API. A run that goes
  on stays in its set, in its partition. Rows that compare equal may
  come in any order, so equal ends join too. Input in the opposite order
  joins nothing this way.
- **Depends on:** a count in a host over sorted, nearly sorted and
  random input; random input must not pay.
- **Capabilities:** relspill
- **Size:** medium, a change with its host.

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
- **Two rules of the bits a level below takes.**
  `group::Group` and `join::Join` split a partition into a level below
  only when the plan's `deeper` says a level of the shape's least
  partitions fits in the bits left and `shared_spill::splits` finds two
  bits left. At a least of 4 partitions the two agree; at 8 the plan's
  is the stricter, and at 2 the split's, which a test of the grouping
  and the scenario "Room, bits and keys" hold. Suggested: one rule in
  one place, the plan's, with the two bits in it; `splits` is private to
  the crate, so no call changes.
- **The models of a table that split show less than their scenarios
  say** (`relspill-closed-decisions`). The scenarios "Participants that
  attach at any phase" and "Participants that send partitions to disk as
  they build" promise that every region is freed once and that each
  participant writes at the flush. The loom models over a table that
  split count no free of a region, let any participant come late to the
  flush, and do not check which one came after the build. Suggested:
  count the frees there as the models of a whole table do, and name the
  late one; or the words narrowed to what the models show.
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
