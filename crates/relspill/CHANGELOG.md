# Changelog

What each version of the crate changes, and what a user must do to
move to it. Versions follow SemVer: before 1.0 a change that breaks
users raises the second number, and any other change the third.

## 0.2.0

Only the machines of the crate decide how a table spills. The calls by
which a host could decide beside its machine are gone, and the files
open with the crate's own letters. What the machines decide is as
before. A host that only steps the machines, counts in the words and
reads them changes nothing, unless it keeps the two marks in its own
code.

### Breaking

- The marks that open a block and a set's trailer are other letters, a
  change of the layout this documentation publishes. `MAGIC` is
  `RELSPILL` and was `TESSSPIL`; `set::TRAILER_MAGIC` is `RELTRAIL` and
  was the number 0x5445_5353_5452_4149. Both are written as a
  little-endian machine writes the letters. No size and no offset
  changes, and `VERSION` stays 3. A host that mirrors the two constants,
  as in a C header, takes the new ones. Each version refuses the other's
  files as damaged, by the rules `Magic` and `TrailerMagic`, so a file
  is read by the version that wrote it.
- `shared_spill::Spill` lost the calls that decide. A machine decides in
  the place of each:
  - `split`, which split a table into partitions: `join::Join` and
    `group::Group`, which answer `Start` and split the words at
    `Event::Made`, and `shared::Build`, which answers `Split` and splits
    them at `Event::Planned`;
  - `evict`, which chose the partition to send to disk and marked it:
    the three machines, after the event `Grown` of a join or a grouping,
    `BuildEnd` of a join, `Batch` of a build, and each `Sent`. They name
    it in `Demote` or `Evict` of a join, `Write` of a grouping and
    `Send` of a build;
  - `set_together`: `shared::Build`, as it sizes the table, by what its
    host answers to `Weigh` in `Event::Weighed`;
  - `start`: `shared::Build`, as a participant begins to probe;
  - `take_alone` and `together`: `shared::Build`, as a participant goes
    round the partitions on disk, in the actions `Round` and `Alone`.
- `shared_spill::splits`, whether a partition read back splits, is gone:
  `join::Join` and `group::Group` answer `Split`.
- `shared_spill::Weights`, `SplitWeights`, `Records`, `Partition` and
  `Memory` are gone, which only these calls took. The weights are fields
  of `join::Params`, `group::Params` and `shared::Params` under their
  old names, but for three: `reserve`, a count of bytes, is `tail` of a
  join, a share of what a partition's outer rows keep in memory, and
  `room` and `key` of a split are `split_room` and `split_key`.
- `phases::Participant::step`, a step of a build without a spill, is
  gone: `shared::Build` steps every build. It takes the words of a spill
  for a table that never spills too, made by `shared_spill::words_for`
  and `Spill::init`. `Participant::round_step` stays, for a round over
  one partition.

### Changed

- The module `shared_spill` tells the two rules of a spill, which
  partition goes to disk and when one read back splits, by the weights
  in the machines' parameters. `Weights` and `SplitWeights` told them
  before.

## 0.1.0

The first version on crates.io.

### Added

- The machines that decide a spill of a hash join, a grouping and a
  sort, each in one process, and of the build of a hash join shared by
  several processes, with the plan of each level.
- The file of a set of spilled blocks, its writer and its reader, the
  packing of chunks of records and of columns, and the checks of the
  bytes that come back.
- The crate's errors, a wrong call or damaged bytes, each naming its
  rule.
- Without the feature `alloc` the crate's own code names nothing of
  `std` or `alloc`; `relhash`, which it builds on, still needs `std`.
