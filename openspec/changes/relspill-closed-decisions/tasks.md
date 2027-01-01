## 1. The crate

Each task keeps the patterns of `.cargo/mutants.toml` on the mutants
they matched, as the design says.

- [ ] 1.1 Two sections in the text of `shared_spill`: which partition
      goes to disk, and when a partition splits; the parameters of
      `Join`, `Group` and `Build` link to them, and no public text links
      to an item that closes; `round_step` gets its own text. Check:
      `RUSTDOCFLAGS="-D warnings" cargo doc --locked -p relspill
      --no-deps`
- [ ] 1.2 The seven calls and the five types become private to the
      crate, `Participant::step` is deleted, and the listing of the API
      and the crate's page follow. Check: `cargo test --locked -p
      relspill`; the documentation as in 1.1; the diff of
      `openspec/specs/relspill/public-api.txt`; `make rust-loom`
- [ ] 1.3 The marks `RELSPILL` and `RELTRAIL`, with the tests of the new
      requirement, which names them, and a new key of the saved inputs
      in `.github/workflows/fuzz.yml`. Check: `cargo test --locked -p
      relspill`; `cargo kani -p relspill`;
      `.github/scripts/check-specs.sh`
- [ ] 1.4 The tests show all that the changed scenarios say: a partition
      that two participants race for adds one to the count of evictions;
      a count of records of 0, and a read of them, past the partitions
      in force is refused; participants of a `Build` start their walks
      at different partitions, the last round the end; one attaches at
      the size through `Build`; and a join does not split a partition
      that holds more than the share of one key. Check: `cargo test
      --locked -p relspill`; `make rust-loom`

## 2. The host

- [ ] 2.1 A change in Tessera removes the six calls and
      `TessSpillWeights` from its C API, with their lists, layout checks
      and texts, over `relspill` 0.1.0. The table of entry points loses
      fields in its middle, so its version,
      `TESS_KERNEL_OPS_ABI_VERSION`, rises, and a test shows that a
      table of the version before is refused. The numbers of the layout
      checks that stay do not change. What their tests showed of a
      call that goes is dropped; what they showed of calls that stay, of
      outputs and of wrong words is kept, with a second machine in the
      place of a split or a send by hand. The test that holds the
      trailer's number takes the crate's constant. The maintainer
      approves that change there. Check: `make rust-check`, `make
      install` and `make installcheck` on a server with injection
      points, and the check of the specs there
- [ ] 2.2 This branch moves onto the main branch with the released
      `relkernels` 0.2.0. A branch of Tessera over it, by a patch of the
      three crates from one checkout in every workspace that uses them,
      with their locks. Check: `cargo metadata --locked`, and as in 2.1
- [ ] 2.3 The comparison of Tessera's machine code, as the measurement
      plan says. Check: the ids of the runs, and every loop longer than
      the base's with its reason, in the description of the pull request

## 3. The version and the close

- [ ] 3.1 `relspill` 0.2.0 in its manifest, in the two locks that name it
      and in the example of `README.md`, and its changelog, in a commit
      that goes before those of section 1. Check: `cargo build
      --locked`; CI's job "Versions against crates.io"; the branch of
      2.2 over it, its manifests naming 0.2.0
- [ ] 3.2 Open the pull request. Check: CI
- [ ] 3.3 `openspec archive relspill-closed-decisions`; the design of
      `relspill` says that only the machines call the two rules, and
      what was refused here; the roadmap gets an entry for the loom
      models of a table that split, which pass where their scenarios
      promise more: they count no free of a region, let any participant
      come late to the flush, and do not check which one came after the
      build; the folder of the change deleted. Check:
      `.github/scripts/check-specs.sh`
- [ ] 3.4 Open the pull request that closes the change. Check: CI
