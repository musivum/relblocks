# Proposal

## Why

The contract of `relspill` has a rule, "One owner for each rule of a
spill": only the crate decides which partition goes to disk, whether a
partition splits, and where each participant goes next. Its machines
keep the rule. Its public API still offers the steps of these decisions
one by one, such as `Spill::evict` or `splits`. Most of them change the
words that a machine works over: a partition that a host marks by itself
looks to the machine of a join like one it sent already, and nothing
says so.

Most of these calls are left from the time before the machines, when a
host wrote the loops. No node of Tessera and no code of the other known
host, a prototype for Tarantool, calls them now: only entry points of
Tessera's C API pass them on. They are 33 of the 738 lines of the API's
listing, and every one is a promise to keep.

The files of a set also still open with the letters of the crate's first
host, `TESSSPIL`. Changing them is a break of a published layout, so it
belongs to the same version.

## What Changes

- **BREAKING** `relspill`: seven calls leave the public API:
  `Spill::split`, `Spill::evict`, `Spill::start`, `Spill::take_alone`,
  `Spill::together`, `Spill::set_together` and `splits`. So do the five
  types that only they take: `Weights`, `SplitWeights`, `Partition`,
  `Records` and `Memory`.
- **BREAKING** `relspill`: `Participant::step` is deleted. The machine
  of a build, `shared::Build`, steps its participants itself.
- **BREAKING** `relspill`: the marks of a block and of a set's trailer
  become the letters `RELSPILL` and `RELTRAIL`.
- The rules that these items' documentation states move into the text
  of the module `shared_spill`, to which the weights in the machines'
  parameters link.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `relspill`: four requirements name the machines that decide, in place
  of the calls that close, and a new one holds the marks of the files.
  A fifth, of the build by several processes, says with them that a
  partition without rows to join is passed over.

## Impact

- Code: `crates/relspill/src/`, mostly `shared_spill.rs`, `phases.rs`,
  `lib.rs` and `set.rs`, `openspec/specs/relspill/public-api.txt`, and
  `.cargo/mutants.toml`, whose patterns name lines. No rule and no step
  of a machine changes.
- The version of `relspill` becomes 0.2.0. `relhash` and `relkernels` do
  not use it.
- This change is measured after the other proposed break, of
  `relkernels`, is released and taken by Tessera: the tool that compares
  machine code builds over all three crates of a checkout, and refuses a
  version that Tessera's main branch does not take yet.
- Tessera, a host in PostgreSQL, offers six of these calls in its own C
  API, and no node of it calls them: `tess_table_spill_split`,
  `tess_table_spill_evict`, `tess_table_spill_splits`,
  `tess_table_spill_start`, `tess_table_spill_take_alone` and
  `tess_build_step`. They leave it with the type `TessSpillWeights`.
  That changes a public API of Tessera, so it is a change of its own
  there.
- The prototype for Tarantool needs no change.
- A file written by 0.1.0 is refused by 0.2.0 as damaged. Such files
  live for one query, so none outlives an upgrade. The whole files among
  the inputs that CI keeps for fuzzing stop at the mark for the same
  reason, so new ones are grown.
