## 1. The host, before the change

- [ ] 1.1 Tessera gives its users PostgreSQL's texts of
      `ArithmeticError` and `TextError` itself, where it holds the
      variant, over `relkernels` 0.1.0; its Rust test of the text
      compares the variant instead. Check: its `make rust-check` and its
      suites, whose expected texts do not change
- [ ] 1.2 `tessera-bench --disasm` takes `--renamed OLD=NEW`, as the
      measurement plan says, and its report lists every loop that became
      longer. Check: the tool's tests, one of them with a
      function that calls a renamed one, and one with benchmark
      programs that differ

Both go into one pull request of Tessera, merged first.

## 2. The public API

Each task moves what names its items: the examples, the links, the
tests, the paths in the spec and the design of `relkernels`, and the
patterns of both files of `.cargo/`. Each is checked by `cargo test
--locked -p relkernels`; `RUSTDOCFLAGS="-D warnings" cargo doc --locked
-p relkernels --no-deps`; the diff of the listing of the API;
`.github/scripts/check-specs.sh`; and the list of mutants that each
pattern matches, as the design says.

- [x] 2.1 The casts and the conversions of decimals, as the design's
      list names them
- [x] 2.2 The module `int16`, with its file and its tests' file, the
      variants of `ArithmeticError`, and the texts of the errors in
      `crates/relkernels/tests/source.rs`
- [x] 2.3 The variants of `Length` and `Piece`, and `WordBlock::Slots`
      with `nulls`
- [x] 2.4 One path for each shared item: `ops` and the new module
      `hash`, with `fmix32` and the shared private constant of a NULL
      key
- [x] 2.5 `decimal::sum` with its adapter goes, and the four functions
      and the constant of `text` become private; their rules move into
      the texts of `pieces`, `lengths` and `Like::parse`. Check besides:
      `cargo kani -p relkernels`
- [x] 2.6 `text::compare` with `TrailingSpaces`
- [x] 2.7 The check of names in `.github/scripts/check-specs.sh`, seen to
      fail on today's listing and to pass `uint8`; the scenario "The
      listing of the public API" names it; the paragraph on PostgreSQL's
      names leaves `crates/relkernels/README.md`. In `CONTRIBUTING.md`
      the sentence on names that stay until a break goes, and "The
      machine code of a host" says how a change of names is compared

## 3. The private names

- [x] 3.1 The private functions and types of `crates/relkernels/src/`,
      and `smallint` in `openspec/roadmap.md`. Check: as in section 2
- [x] 3.2 The names of the tests and of `crates/relkernels/tests/datums.rs`,
      and the scenarios of the spec that name them. Check: as in
      section 2

## 4. The host, over the change

- [x] 4.1 A branch of Tessera with the new names, and with a test that
      each of the two `bool`s of `tess_text_compare` reaches its own
      parameter, over equal strings and strings that differ only in
      trailing spaces. Its
      last commit, never merged, patches the three crates from one
      checkout, since they share `relhash`'s types, in every workspace
      that uses them, and moves the locks. Check: `cargo metadata
      --locked`, `make rust-check`, `make install` and `make
      installcheck`, and the check of the specs there
- [x] 4.2 The comparison of Tessera's machine code, as the measurement
      plan says, from the commit before the patch, with the list of
      pairs and of every loop longer than the base's. Check: the ids of
      the runs in the description of the pull request

## 5. The version and the close

- [x] 5.1 `relkernels` 0.2.0 in its manifest, in `Cargo.lock` and in the
      example of `README.md`, and its changelog, in a commit that goes
      before those of section 2. Check: `cargo build --locked`; CI's job
      "Versions against crates.io"; the branch of 4.1 over it, its
      manifests naming 0.2.0
- [ ] 5.2 Open the pull request. Check: CI
- [ ] 5.3 `openspec archive relkernels-neutral-api`; `relkernels`'
      design says where its names come from, in the place of the
      decision not to rename `bpchar` and `WordBlock::Datum`, and what
      was refused here, one module for two widths and one way to pass a
      mask; the roadmap's entry of the error without `anyhow` names
      both, to weigh them in that break, and its entry
      `relhash-counts-boundary` names `TableMut::each_payload`, which no
      host calls; the folder of the change deleted. Check:
      `.github/scripts/check-specs.sh`
- [ ] 5.4 Open the pull request that closes the change. Check: CI
