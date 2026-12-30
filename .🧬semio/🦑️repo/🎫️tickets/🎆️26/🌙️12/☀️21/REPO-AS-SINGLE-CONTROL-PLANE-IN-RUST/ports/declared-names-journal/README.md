# 📓️ Declared names: build-time derivation digest and a safe change journal

Two patches, one content:

- `names.patch` applies on the live tree without turn 17.
- `names.after-turn17.patch` applies on the tree with turns 6, 7 and 17 (entrypoint beside `ensure_beside`; producer `Cargo.toml` beside the
  source-set dependency). Apply exactly one of the two.

## What it does

- Memo key = `memoFormat` + the digest of the deriving code and schemas, taken at build time (`derivation.rs`, `build.rs`). Since turn 17
  `inputs/driver.rs` includes policy files outside the producer module, the after-turn17 patch seals every file a sealed source builds from.
  `semio-framework-repo-cargo-source-set` is named as beside the derivation (it names compile inputs, not declared names).
- The change journal is trusted only while every doubt is absent: root identity, volume or journal id, event number and clock running
  forward, nothing dropped or asking for a rescan, replay within `journalBoundMilliseconds` (400, or 1000 without stat proofs). Otherwise
  the stat proofs answer.
- `repo show projects` and other catalogue reads do not wait for the mesh step.

## State

| Part | State |
| --- | --- |
| `names.patch`, producer, folder-watch, mesh ensure | built and tested on macOS before turn 17: producer 36 + 2 + 7, mesh ensure 10, random journal test 120 of 120 by journal; `check --tests` for x86_64 Linux and Windows (not executed there) |
| folder-watch | one test (`a_full_journal_starts_a_new_one…`) failed before for its own arithmetic; fixed in the patch, the suite has not run again since |
| entrypoint and script-runtime hunks | not compiled (need `repo-cli`) |
| `names.after-turn17.patch` | replays on the turn-17 copy; not compiled, no test run |
