# Lane ENF: native `repo cargo` source-boundary check (12/12)

## Done
- Rust twin of the TS boundary counter, called from the native `repo cargo` verb before admission for check/build/run/rustc/clippy/doc/bench/test/lint (`lint` = clippy over all targets; test entries counted for `test`, `--tests`, `--all-targets`, `lint`).
  - New `limits/🚧️boundary/🦀️.rs` (`boundary::admit`, mounted `pub` in the limits-command crate). Counts authored files/bytes/active lines (max over entries and cfg sets) and embedded data apart, exactly as `limitsMeasureCrateV1`/`rustSourceCountsV1`.
  - `📥️source/🦀️.rs` walker rows now carry `{lines, bytes, embedded}` (`Row`); `limits/🦀️crates/🦀️.rs` gained the shared `walk` visitor (the old `measure` uses it) and the crate's own `rust-source-boundary` (files/bytes/lines).
  - `package-manifest::manifests` resolves `-p` names to manifests; `cargo/🦀️.rs::boundary` is called in `try_run` right after `release_private_caller`, for the test/lint path as well as the compile path.
- Schema-first: `limits/🚧️boundary/🔣️.json` (policy: `enforcement: refuse|report`, `warnBasisPoints`, `embedded` ceiling, verb lists) + `🧬️schema/🔣️.json` (Policy, Words, Shape, Fixture). The policy is read from the checkout at run time, so flipping the switch needs NO install and no env var.
- Rollout: `enforcement` is `report`. Over-boundary crates print a loud bilingual `WARNING: Rust crate X is over its source boundary for cargo test (files): 34 of 32 files, ...` line (texts `boundary.reported/refused/pressure` in limits texts) and the command continues. The TS early check (`admitCargoBoundaryEarlyV1`) honours the same switch (reports via `warn`); `ports.enforcement` is a test-only override.
- Shared fixture `limits/🚧️boundary/🧪️tests/🧫️fixtures/🔣️.json`: 17 word rows and 16 crate shapes (mod tree, #[path], cfg(test) unit, tests/examples/benches, declared [[test]], embedded data, embedded ceiling, own boundary, 90% warning, no entries) with expected counts incl. test entries; independent Python oracle `🐍️oracle.py`.

## Flip to refuse (coordinator)
After TS1-TS5 post done: set `"enforcement": "refuse"` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🚧️boundary/🔣️.json`, and update the one TS assertion `policy.enforcement toBe "report"` in `🚧️boundary/🧪️tests/🟦️.ts`. The native verb needs the install below to run the check at all.

## Verified-by
- Rust: `repo cargo ... test -p semio-framework-repo-limits-command --lib`: 4/4 boundary tests pass (words vector, 16 shapes vs fixture, refuse vs report switch with counts in text, compiled policy).
- TS: bun tests 11/11 (limits boundary twin + python oracle agree with the fixture; cargo boundary tests incl. new report-mode and test-entry cases), limits crates/limits/command tests 23 pass.
- repo-cli compile of the hook: `check -p semio-framework-repo-cli` failed before reaching it, in the known `semio-framework-replica-engine` error (E0382 borrow of moved `base`, a peer's crate, m11 fault). The hook is therefore UNVERIFIED by compile.

## Not done
- Not run through an installed binary (needs INSTALL). The hook in `cargo/🦀️.rs` and `package_manifest::manifests` are only compile-checked via `check -p semio-framework-repo-cli` (result below if finished).
- Transitive path dependencies are not measured (same as TS). Unknown enforcement values fail closed to refuse.
