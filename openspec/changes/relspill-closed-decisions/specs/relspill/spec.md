# Spec Delta

## ADDED Requirements

### Requirement: The marks of the files
Every block SHALL open with the word
[`MAGIC`](../../../crates/relspill/src/lib.rs), and the trailer of a
set's file with the word
[`TRAILER_MAGIC`](../../../crates/relspill/src/set.rs), the letters
`RELSPILL` and `RELTRAIL` as a little-endian machine writes them: they
name the crate and no host. A block or a file with another word there
SHALL be refused as damaged.

#### Scenario: The words written
- **WHEN** a header and a set's file are written
- **THEN** the bytes of the two marks are those of the letters, given by
  the test itself, as words in the machine's order
- **Verified by:**
  `crates/relspill/src/lib.rs::a_header_opens_with_the_letters_of_the_crate`,
  `crates/relspill/src/set/reader.rs::a_trailer_opens_with_the_letters_of_the_crate`

#### Scenario: The marks of the first version
- **WHEN** a header and a file, sound but for the marks `TESSSPIL` and
  the trailer's of 0.1.0, are read
- **THEN** both are refused as damaged, each by the rule of its mark
- **Verified by:**
  `crates/relspill/src/lib.rs::a_header_opens_with_the_letters_of_the_crate`,
  `crates/relspill/src/set/reader.rs::a_trailer_opens_with_the_letters_of_the_crate`

## MODIFIED Requirements

### Requirement: The words of a spill
A table that spills SHALL keep its decisions in the words that
[`Spill`](../../../crates/relspill/src/shared_spill.rs) draws, as many
as [`words_for`](../../../crates/relspill/src/shared_spill.rs) gives
for 1 to 65536 partitions: a process's own spill in its own memory, a
shared table's in memory every participant maps. The words of a process
and the shared words SHALL take the same steps, the second by atomic
operations. A table SHALL be split once: the first split holds for every
participant.
[`Spill::add_bytes`](../../../crates/relspill/src/shared_spill.rs) SHALL
answer whether the bytes in memory pass the budget, and no count SHALL
go below zero or past 2^64 - 1: a call that would leaves the words as
they were.

#### Scenario: The count of words
- **WHEN** the words are sized for 1, 4 and 65536 partitions, and for 0
  and 65537, and words of another count are given
- **THEN** the first three are 15, 30 and 327690 words, and the others
  are refused
- **Verified by:**
  `crates/relspill/src/shared_spill.rs::the_words_are_sized_for_1_to_65536_partitions`;
  `crates/relspill/src/shared_spill.rs::words_attach_only_as_words_for_sizes_them`

#### Scenario: Own and shared words
- **WHEN** the same steps run over a process's own words and over shared
  ones
- **THEN** every answer is the same
- **Verified by:**
  `crates/relspill/src/shared_spill.rs::local_words_choose_as_shared_ones_do`

#### Scenario: The first split holds
- **WHEN** two participants whose bytes together pass the budget split
  the table at once, into 4 and into 8 partitions
- **THEN** the first split holds for both, and a count not a power of
  two is refused
- **Verified by:**
  `crates/relspill/src/loom.rs::participants_past_the_budget_agree_on_one_split`;
  `crates/relspill/src/shared/tests.rs::a_table_past_its_budget_splits_once_its_plan_is_published`;
  `crates/relspill/src/shared_spill.rs::the_first_split_holds_and_the_largest_partition_goes_to_disk`

#### Scenario: The budget
- **WHEN** bytes up to the budget, past it, below zero and past 2^64 - 1
  are added, the last to a total past which a partition's count would
  still go, and records past 2^64 - 1
- **THEN** the first is not over, the second is, and the others fail
  and leave the words, own or shared, as they were; against another
  participant's call that takes away what it did not add, no count
  wraps, and a call whose second count refuses gives the first one its
  part back
- **Verified by:**
  `crates/relspill/src/shared_spill.rs::a_total_equal_to_the_budget_is_not_over`;
  `crates/relspill/src/shared_spill.rs::a_counter_never_goes_below_zero`;
  `crates/relspill/src/shared_spill.rs::counts_past_their_words_are_refused`;
  `crates/relspill/src/shared_spill.rs::a_refused_update_leaves_the_words_as_they_were`;
  `crates/relspill/src/shared_spill.rs::a_refused_second_count_gives_the_first_its_part_back`;
  `crates/relspill/src/loom.rs::a_refused_addition_lends_no_bytes_to_another_call`;
  `crates/relspill/src/loom.rs::a_refused_taking_away_gives_the_partition_back`

### Requirement: Sending partitions to disk
When the memory passes its limit, the machines
[`Join`](../../../crates/relspill/src/join.rs),
[`Group`](../../../crates/relspill/src/group.rs) and
[`Build`](../../../crates/relspill/src/shared.rs) SHALL choose the
next partition to send to disk, mark it so and name it in an action, by
the one rule that the module
[`shared_spill`](../../../crates/relspill/src/shared_spill.rs)
documents: the partition with the most bytes, as the weights of the
machine's parameters count them, while the memory passes a share of the
limit; then, once one is on disk, those in memory that hold too few of
the records. A `Build` SHALL weigh the bytes its shared words count
against their budget, the other two the bytes their host measured
against its limit. The public API SHALL have no call that chooses or
marks a partition beside the machines. A partition SHALL be marked and
counted once, by the participant whose mark set its flag; one already on
disk SHALL be chosen again when that rule finds it the next, and its
holder SHALL then free what it holds of it. A `Join` and a `Group` SHALL split a
partition read back by the second rule of that module, and only where a
level of their shape fits in the bits left.

#### Scenario: The weights
- **WHEN** a grouping, a join and a shared build with weights of their
  own pass their limits, with partitions of several sizes in memory
- **THEN** the grouping sends the largest from its start down to its
  target; the join counts a reserve for its tails, and sends also the
  partitions left in memory once they hold under a quarter of the
  records; and the build sends no more in a check than its weights allow
- **Verified by:**
  `crates/relspill/src/group/tests.rs::the_largest_partitions_go_from_start_to_target`;
  `crates/relspill/src/join/tests.rs::the_rule_sends_the_largest_until_the_memory_fits`;
  `crates/relspill/src/join/tests.rs::the_weights_set_the_reserve_and_the_shares_of_a_check`;
  `crates/relspill/src/shared/tests.rs::a_check_sends_as_many_as_its_weights_allow`;
  `crates/relspill/src/shared_spill.rs::a_join_keeps_reserve_for_its_tails_and_a_quarter_in_memory`

#### Scenario: Marked once
- **WHEN** two participants send the largest partition at once, and a
  participant meets a partition that another one sent
- **THEN** it is marked and counted once, and the other participant is
  told to write its own chunks of it
- **Verified by:**
  `crates/relspill/src/loom.rs::a_partition_goes_to_disk_once`;
  `crates/relspill/src/loom.rs::participants_write_every_partition_another_sent_to_disk`;
  `crates/relspill/src/shared/tests.rs::a_batch_writes_what_others_sent_then_sends_the_largest`

#### Scenario: A partition chosen again
- **WHEN** a partition on disk holds the most bytes again, with a
  weight of 1, of a half and of 0 for the partitions on disk
- **THEN** with the weight of 1 it is chosen again and counted once;
  with a smaller one the partition in memory that then weighs more goes
  instead
- **Verified by:**
  `crates/relspill/src/group/tests.rs::a_partition_on_disk_weighs_its_new_bytes_by_spilled`;
  `crates/relspill/src/shared_spill.rs::a_grouping_goes_from_its_start_down_to_its_target`

#### Scenario: Room, bits and keys
- **WHEN** partitions read back are smaller and larger than the share of
  the free memory that the weights name, leave two bits of the hash and
  the bits of a level of the machine's shape or fewer, and hold more or
  less of their level's rows than the share that a join's weights give
  for one key
- **THEN** only one that is larger, leaves both and, where a join names
  that share, holds less than it, splits; and the rule refuses a level
  past the 32 bits of the hash
- **Verified by:**
  `crates/relspill/src/join/tests.rs::a_split_weighs_a_chunk_of_outer_rows_and_the_join_s_limit`;
  `crates/relspill/src/join/tests.rs::a_partition_with_the_share_of_one_key_does_not_split`;
  `crates/relspill/src/join/tests.rs::no_partition_splits_where_no_level_of_the_shape_fits`;
  `crates/relspill/src/group/tests.rs::no_partition_splits_where_no_level_of_the_shape_fits`;
  `crates/relspill/src/group/tests.rs::a_partition_splits_only_with_two_bits_left_past_its_level`;
  `crates/relspill/src/shared_spill.rs::a_partition_splits_past_its_room_with_bits_left_and_many_keys`;
  `crates/relspill/src/shared_spill.rs::a_level_past_the_bits_of_the_hash_is_refused`

#### Scenario: No call beside the machines
- **WHEN** the crate's public API changes
- **THEN** CI fails until the listing of it, which holds no call that
  chooses, marks, splits or takes a partition, is changed in review
- **Verified by:**
  `.github/workflows/ci.yml::diff -u openspec/specs/relspill/public-api.txt`

### Requirement: The phases of a shared build
A participant of a shared build, a
[`Build`](../../../crates/relspill/src/shared.rs), SHALL step
through the phases that
[`phases`](../../../crates/relspill/src/phases.rs) lists, which the
host's barrier separates, and never wait itself: each step returns an
[`Action`](../../../crates/relspill/src/shared.rs), the host does it,
and the barrier's answer goes into the next step. A participant that
attaches late SHALL join the phase the others are in. A participant in
no known state, or a phase past the last after an attach, SHALL be a
wrong call. The participants SHALL count the build in the four
[`Counters`](../../../crates/relspill/src/phases.rs) they share: each
chunk number goes to one call, and a count past 2^64 - 1 is refused. A
participant that leaves while it probes SHALL first mark a
[`StopWord`](../../../crates/relspill/src/phases.rs), and the last
participant to leave SHALL then return no record without a mark.

#### Scenario: A participant alone
- **WHEN** one participant attaches at the first phase of a build with
  records and is elected at the size and last at its leave, over a table
  that never split, and over one that did
- **THEN** it builds, sizes, links, probes and frees, and waits between
  the phases; over the table that split it also writes or keeps each
  partition before the size, and writes the outer side before the probe
- **Verified by:**
  `crates/relspill/src/shared/tests.rs::a_table_that_never_split_writes_nothing`;
  `crates/relspill/src/shared/tests.rs::a_table_that_split_writes_its_partitions_on_disk_and_keeps_the_others`

#### Scenario: A participant that attaches late
- **WHEN** a participant attaches at each phase from the flush to the
  free
- **THEN** it does that phase's work, or waits at the size, or leaves
  at the free, and then the phases after it
- **Verified by:**
  `crates/relspill/src/shared/tests.rs::a_late_participant_skips_the_writes_of_a_table_that_never_split`;
  `crates/relspill/src/shared/tests.rs::a_late_participant_catches_up_at_the_flush`;
  `crates/relspill/src/shared/tests.rs::a_late_participant_waits_at_the_size`;
  `crates/relspill/src/shared/tests.rs::a_late_participant_catches_up_at_the_outer_side_and_the_probe`;
  `crates/relspill/src/phases.rs::a_late_participant_joins_the_phase_the_others_are_in`

#### Scenario: A state or a phase unknown
- **WHEN** a participant holds a state no step makes, or an attach
  answers a phase past the last
- **THEN** the step is a wrong call
- **Verified by:**
  `crates/relspill/src/shared/tests.rs::the_machine_refuses_what_is_no_step`;
  `crates/relspill/src/phases.rs::an_unknown_state_is_an_error`;
  `crates/relspill/src/phases.rs::an_attach_past_the_last_phase_is_an_error`

#### Scenario: Participants that count a build
- **WHEN** three participants number chunks, report records and NULL
  bits, and add duplicates at once, and a count passes 2^64 - 1
- **THEN** no number is given twice, the records and the duplicates are
  their sums and the NULL bits their OR, and the count past the word is
  refused
- **Verified by:**
  `crates/relspill/src/phases.rs::participants_count_a_build_at_once`;
  `crates/relspill/src/loom.rs::three_participants_attach_at_any_phase`;
  `crates/relspill/src/phases.rs::counts_past_their_words_are_refused`

#### Scenario: A participant that stops while it probes
- **WHEN** one of two or three participants of a shared table stops
  while it probes, in every order of their steps within the model's
  bound of preemptions; when the model of two marks
  the word only after that participant left; and when a participant
  asks to stop before it probes or after it left
- **THEN** the last participant to leave sees the mark, and with the
  late mark the model reports a last one that missed it; out of the
  probe nothing is marked
- **Verified by:**
  `crates/relspill/src/loom.rs::the_last_participant_sees_one_that_stopped_while_it_probed`;
  `crates/relspill/src/loom.rs::a_stop_marked_after_leaving_goes_unseen`;
  `crates/relspill/src/shared/tests.rs::a_participant_stops_only_while_it_probes`

### Requirement: The rounds over a partition on disk
After a shared build that spilled, its participants SHALL go round the
partitions on disk, each from a place of its own, as the actions of
[`Build`](../../../crates/relspill/src/shared.rs) tell them. One
without rows to join SHALL be passed over. Of the others, one that the
participant elected at the size marked, as it has chunks, no more than a
round's directory holds, and fits with its index in one participant's
memory, SHALL be joined by all of them in a round, with a barrier of its
own and the phases from
[`ROUND_ELECT`](../../../crates/relspill/src/phases.rs) to
[`ROUND_FREE`](../../../crates/relspill/src/phases.rs), stepped by
[`Participant::round_step`](../../../crates/relspill/src/phases.rs).
Any other SHALL go whole to one participant only. A participant that
attaches to a round late SHALL load the files still left, probe, or
leave at once at the free, and an attach that answers a phase past the
round's last SHALL be a wrong call.
[`Spill::take_file`](../../../crates/relspill/src/shared_spill.rs)
SHALL give each number of a partition's files to one participant. A
partition past the partitions in force SHALL be refused, by a count of
records also when it adds none and reads none, and so SHALL a file
number past 2^32 - 1.

#### Scenario: Rounds of several participants
- **WHEN** two or three participants join a round at any phase, load
  its files and probe it
- **THEN** every file is loaded once, every key is found, and the round
  is freed once
- **Verified by:**
  `crates/relspill/src/loom.rs::two_participants_load_a_partition_and_probe_it`;
  `crates/relspill/src/loom.rs::three_participants_join_a_round_at_any_phase`

#### Scenario: A round alone and late
- **WHEN** one participant attaches at each phase of a round, and at a
  phase past the last
- **THEN** its actions follow the phases from the one it attached at,
  and the phase past the last is a wrong call
- **Verified by:**
  `crates/relspill/src/phases.rs::a_round_elects_allocates_loads_probes_and_frees`;
  `crates/relspill/src/phases.rs::an_attach_past_the_last_phase_is_an_error`

#### Scenario: Taken once
- **WHEN** two participants take the files of a partition, and take it
  whole, at once, and participants ask where to start their rounds
- **THEN** each file goes to one of them, the partition to one, and the
  starts go round the partitions; a partition past those in force, by a
  count of records too that adds none and reads none, or a file number
  past 2^32 - 1, is refused
- **Verified by:**
  `crates/relspill/src/shared/tests.rs::the_size_marks_the_partitions_a_round_joins_together`;
  `crates/relspill/src/shared/tests.rs::the_partitions_on_disk_are_joined_together_alone_or_released`;
  `crates/relspill/src/shared/tests.rs::participants_start_their_walks_at_partitions_of_their_own`;
  `crates/relspill/src/loom.rs::participants_take_each_partition_alone_once_and_join_the_rounds`;
  `crates/relspill/src/loom.rs::files_and_a_whole_partition_go_to_one_participant_each`;
  `crates/relspill/src/shared_spill.rs::files_and_partitions_are_taken_once`;
  `crates/relspill/src/shared_spill.rs::counts_past_their_words_are_refused`

### Requirement: A build by several processes and its rounds
The crate SHALL provide a state machine for a hash table that several
processes build together and that may spill,
[`Build`](../../../crates/relspill/src/shared.rs), with its phases and
its rounds over the partitions on disk. A participant MAY attach at any
phase of the build, or to a round in progress, and MAY leave early. A
participant that comes after the in-memory part of the build is freed
SHALL find no work. Each partition on disk with rows to join SHALL be
joined once, by one participant alone or by all of them together in its
round. Every
region SHALL be freed once, and the participants SHALL agree on one
split.

#### Scenario: Participants that attach at any phase
- **WHEN** loom models run two or three participants that attach at
  any phase of a build, of a build that spills or of a round, and two
  that go round the partitions on disk of a table that split
- **THEN** every key is found, every partition on disk is joined once,
  and every region is freed once
- **Verified by:**
  `crates/relspill/src/loom.rs::three_participants_attach_at_any_phase`;
  `crates/relspill/src/loom.rs::participants_write_every_partition_another_sent_to_disk`;
  `crates/relspill/src/loom.rs::three_participants_join_a_round_at_any_phase`;
  `crates/relspill/src/loom.rs::participants_take_each_partition_alone_once_and_join_the_rounds`

#### Scenario: Participants that send partitions to disk as they build
- **WHEN** a loom model runs two participants that append to a table
  split past its budget, each attaching at any phase
- **THEN** a partition one sends to disk the other writes too, and at
  the flush each writes the partitions on disk and keeps the others
- **Verified by:**
  `crates/relspill/src/loom.rs::participants_write_every_partition_another_sent_to_disk`;
  `crates/relspill/src/shared/tests.rs::a_batch_writes_what_others_sent_then_sends_the_largest`

#### Scenario: Participants that pass the budget at once
- **WHEN** a loom model runs two participants whose counts each pass
  the budget of a table not split yet
- **THEN** one split holds, both make their levels of it, and neither
  sees the split before what it reads of it is published
- **Verified by:**
  `crates/relspill/src/loom.rs::participants_past_the_budget_split_once_their_filter_is_published`;
  `crates/relspill/src/shared/tests.rs::a_table_past_its_budget_splits_once_its_plan_is_published`

#### Scenario: A participant that attaches after the split
- **WHEN** a participant attaches after the others agreed on a split
- **THEN** it takes the level the others made before it writes its
  partitions, writes its outer rows or probes
- **Verified by:**
  `crates/relspill/src/shared/tests.rs::a_late_participant_catches_up_at_the_flush`;
  `crates/relspill/src/shared/tests.rs::a_late_participant_catches_up_at_the_outer_side_and_the_probe`;
  `crates/relspill/src/loom.rs::participants_write_every_partition_another_sent_to_disk`

#### Scenario: A participant that comes after the build
- **WHEN** a participant attaches after the in-memory part of the build
  is freed
- **THEN** the machine tells it that it has no work, and the rounds of
  the others go on
- **Verified by:**
  `crates/relspill/src/shared/tests.rs::a_late_participant_skips_the_writes_of_a_table_that_never_split`;
  `crates/relspill/src/loom.rs::participants_take_each_partition_alone_once_and_join_the_rounds`

#### Scenario: A partition taken alone
- **WHEN** one participant takes a whole partition on disk
- **THEN** the machine tells that participant alone to join it, and no
  other participant joins it
- **Verified by:**
  `crates/relspill/src/shared/tests.rs::the_partitions_on_disk_are_joined_together_alone_or_released`;
  `crates/relspill/src/loom.rs::participants_take_each_partition_alone_once_and_join_the_rounds`
