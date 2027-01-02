# Design

## Context

A **spill** writes a part of a hash table to disk when the table passes
its memory limit. The table is split into **partitions** by bits of the
hash, and partitions go to disk one by one. `relspill` takes the
decisions of this work, and its **host**, a program that has the files
and the memory, does what they say. Two hosts are known: Tessera, batch
execution for PostgreSQL, and a prototype for Tarantool.

The crate decides in **machines**: `join::Join`, `group::Group`,
`group::Rows`, `sort::Runs` and `shared::Build`, the last for a build by
several processes. A host reports an event, and the machine answers with
the next action. The machines came later than the rules inside them.
Before that a host's node wrote the loop itself, and called the rules
directly: "which partition goes now", "does this one split".

Both ways are public today, and they do not mix. A host that calls
`Spill::evict` beside a machine marks a partition behind its back. A
`Join` takes a partition with the flag for one that went already: if the
rule chooses it again, the action is `Evict`, which frees the tail of a
partition on disk, and not `Demote`, which sends one from memory; if the
weights leave out the partitions on disk, it is not chosen again. A
`Build` does see the mark at its next check, since other participants
set such marks too, but its limit of partitions sent in a check does not
count that one.

## Goals / Non-Goals

**Goals:**

- No public call changes the state of a machine's spill by a decision
  that the contract gives to the crate.
- No public item whose only use is inside a machine.
- A host still finds each rule in full from where it sets the weights.
- No letters of a host in the files.

**Non-Goals:**

- No rule, no weight and no step of a machine changes, and no count in
  the shared words moves.

## Decisions

### What closes

Was, and who calls it in the crate. Will be: private to the crate.

- `Spill::split`: `Join`, `Group` and `Build`, when a table first
  spills.
- `Spill::evict`: `Build`. `Join` and `Group` call its inner form
  already.
- `Spill::set_together`: `Build`, as it sizes the table.
- `Spill::start`: `Build`, as a participant begins to probe.
- `Spill::take_alone`: `Build`, as it goes round the partitions on disk.
- `Spill::together`: `Build`, there too. It changes nothing, but it
  reads what `Build` itself decided and answers by an action.
- `splits`: `Join` and `Group`, for a partition read back. It changes
  nothing either, but to ask it is to decide the same thing twice.
- The types `Weights`, `SplitWeights`, `Partition`, `Records` and
  `Memory`: arguments of the calls above and of nothing else that is
  public.

`Participant::step` is deleted rather than closed: it only passes its
arguments on to the function that `Build` calls, so nobody in the crate
would be left to use it.

### What stays

- `Spill::init`, `partitions`, `add_bytes`, `bytes`, `add_records`,
  `records` and `take_file`: a host counts what it stores and takes
  numbers of files. None of them decides.
- `Spill::on_disk`, `alone` and `evictions`: they read what the words
  hold, whether a partition went to disk, whether one participant took
  it whole, and how many went. A host shows them to its users and its
  tests.
- `words_for`, `check_words`, `LocalSpill` and `SharedSpill`: a host
  makes the words and gives them to a machine.
- `Participant::new`, `phase`, `round_step` and `stop`: a round over one
  partition has no machine of its own, and a host steps it by them. What
  comes next is the crate's answer there too. `round_step` says today
  that it works as `step`; it gets its own text of replies and errors.
- `plan::plan` and `plan::expected`: they plan a level by the crate's
  rule and change no state. A host calls them before a machine is there,
  to size the memory it gives to one, and when a `Build` asks for the
  plan of its split.
- The constants of the phases and the numbers of the actions, which a
  host may mirror.

### Where the rules are written

The parameters of each machine hold the weights as plain numbers, and
their text says "as `Weights` names them". With `Weights` closed, that
link leads nowhere, and the documentation no longer builds. So the text
of the module `shared_spill` gets two sections: which partition goes to
disk, and when a partition splits. Each states its rule, names its
weights and says what each of them does. The parameters link to the
sections.

- **Refused: keep the five types public, as documentation.** A type that
  no public call takes is a riddle to its reader.
- **Refused: write the rule at the parameters of each machine.** Three
  copies of one rule would drift apart.

### The marks of a file

Was: a block opens with the word of the letters `TESSSPIL`, in the order
a little-endian machine writes them, and a set's trailer with the number
0x5445_5353_5452_4149, the letters `TESSTRAI` from its highest byte
down. Will be: `RELSPILL` and `RELTRAIL`, both written as
`u64::from_le_bytes`, so that both read as letters in a dump of a file
on a little-endian machine.

The version of the format stays 3: it counts the layouts under one mark,
and a block with the old mark is refused before its version is read. The
chunk of columns keeps its mark, `COLS`, which names no host.

The check of the public API does not see the value of a constant, and a
writer and a reader that change together agree on any value. So the tests
give the letters themselves, and feed the marks of 0.1.0 to the readers.

## What we do not do

- **A machine for a round over one partition.** It would close
  `round_step` as well. A host's join would be rewritten for it, and it
  decides nothing that the crate does not decide today.
- **The actions of a build and of a round as two types.** `round_step`
  returns `phases::Action`, whose variants for a build it will never
  give. Two types would say so, and could keep the numbers, but close no
  decision. The text of `round_step` lists the actions it gives.
- **A hidden public path for the tests of a host.** Tessera's tests call
  `split` and `evict` to play another participant. A second `Build` over
  the same words plays it by the real rule: it passes the budget, is
  given a plan, and sends by weights that choose the partition the test
  wants.

## Risks / Trade-offs

- [A host we do not know calls a closed function] → the changelog names,
  for each, the machine that takes the decision; 0.1.0 stays on
  crates.io.
- [Tests in the crate call the closed functions] → they are unit tests,
  loom models and proofs inside the crate, and go on as they are. The
  fuzz targets use only what stays.
- [The inputs of set files that fuzzing saved are refused at the mark] →
  they live in CI's cache, which gets a new key, so that the targets
  grow new ones, as they grew the old; the hour a target before the
  release does most of it.
- [A pattern of `.cargo/mutants.toml` names a line that moved] → each
  commit compares what every pattern matches before and after it, in
  the list of `cargo mutants --no-config --list --line-col true`.
- [Two versions of the crate in one host read each other's files] → they
  refuse them by the mark, as damaged, and never read a wrong value.

## Measurement plan

Only what is visible changes, and the two marks, so a host's loops
should compile to the same instructions. This is shown, not assumed: the
comparison of Tessera's machine code by "The machine code of a host" in
`CONTRIBUTING.md`, in one run without `--bench`, one for each program
that it skips, `sort`, `table_passes` and `count_filters`, and with
`--module kernels` and `--module nodes`. Both sides take one revision of
Tessera, the one that no longer offers the six calls, since it builds
over both checkouts; and both checkouts hold one version, so 0.2.0 is
raised after the comparison. Functions that write or check a mark differ
by the number alone, and the tool tells such a difference apart. The
threshold: no loop has more instructions. Nothing is timed.

## Steps

1. The rules move into the text of `shared_spill`, and the parameters
   link to it.
2. The calls and the types close, with the listing of the API.
3. The marks change.
4. Tessera's half: its change that removes the six calls.
5. The branch moves onto the main branch with the released `relkernels`
   0.2.0. Then the machine code, and the version 0.2.0 of `relspill`,
   whose commit goes before the others of the branch: CI compares the
   API with crates.io by the version, so each commit passes that check
   too.
6. The close. The release comes after it, and then Tessera's branch
   drops its patch, takes the release, runs its suites again and is
   merged, as "A change with its host" in `CONTRIBUTING.md` says.

## Files

- `crates/relspill/src/shared_spill.rs`: the rules, and what closes.
- `crates/relspill/src/phases.rs`: `Participant::step`, and the text of
  `round_step`.
- `crates/relspill/src/join.rs`, `crates/relspill/src/group.rs`,
  `crates/relspill/src/shared.rs`: links of their texts.
- `crates/relspill/src/lib.rs`, `crates/relspill/src/set.rs`: the marks.
- `crates/relspill/README.md`: the list of the modules.
- `crates/relspill/CHANGELOG.md`: what closed, with the machine that
  decides in its place, and the two marks.
- `.cargo/mutants.toml`: the lines of its patterns.
- `.github/workflows/fuzz.yml`: the key of the saved inputs.
- `openspec/roadmap.md`: its entry of the two rules of a level's bits
  says that a join plans no shape, and a join does check it now.
- `openspec/specs/relspill/public-api.txt`: the listing.
- `crates/relspill/Cargo.toml`, `Cargo.lock`,
  `crates/relspill/fuzz/Cargo.lock`, `README.md`: the version.

## Tests

- `cargo test --locked -p relspill`, its loom models and its proofs by
  Kani: the rules, as before.
- CI's documentation of the crate, with every warning an error: no text
  links to an item that closed.
- Tests of the two marks by their letters, and of the marks of 0.1.0
  refused, in `crates/relspill/src/lib.rs` and
  `crates/relspill/src/set/reader.rs`; CI runs them under Miri in the
  other order of bytes too.
- The suites of Tessera over the branch.
