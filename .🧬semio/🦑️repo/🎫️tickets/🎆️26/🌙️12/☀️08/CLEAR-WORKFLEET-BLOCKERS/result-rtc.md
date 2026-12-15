# RTC result (14 Dec, 22:07)

## Done
Cause groups from CRT run `20261214T195515557Z-79806-dd8nsa` (56 errors; the `crt` logs named in the brief were not under `🗑️generated`, I used the repo run cache), and their fixes:

| Crate | Cause | Fix |
|---|---|---|
| semio-framework-pack-record (lib test) | missing `serde`, `serde_json`, `semio_framework_dsl` | already declared as dev-dependencies in the live manifest; nothing to add |
| semio-framework-pack-record | missing `semio_framework_dsl_record_derive` (`text-list-witness/tests.rs`, also the `DerivedAckFixture` errors) | dev-dependency `semio-framework-dsl-record-derive` added to its `Cargo.toml` |
| semio-framework-pack-record | tests used the old `ControlledRetirement` API (`step(grant)`, 3-arg `RetainedAllocationEffect::new`, `unwrap` on `RetainedWorkPoll`) in `📖️record-decode` and `🚪️document-codec` | both now call the existing `🧪️tests/♻️retirement-helper.rs` `step(owner, grant)`; that file was unmounted, now mounted as `#[cfg(test)] pub(crate) mod retirement_helper` in the pack-record `🦀️.rs` |
| semio-framework (`original_kernel_retirement`, `kernel-event-receiving`) | missing `serde_json`, `base64`, native-owned and testing crates | manifest already declares all; check green with no edit |
| semio-os-store-codec-registry | `receiving/🦀️.rs` re-exported `OriginalOwnedPairJob`, `OriginalPairIdentity`, `OriginalPairStage`, `OriginalTypedPairStage`, but `pair/🧩️job` was never mounted (added unmounted in commit 0aa75758822) and was unfinished | decision: unfinished, not a removal (coordination line 14 22:1x). Mounted `🧩️job` in `pair/🦀️.rs` and `🔐️owned` in `🧩️job/🦀️.rs`; implemented the missing pieces in `🧩️job/🦀️.rs`: `OriginalPairIdentity`, alias `OriginalVerifiedPair<P>=(P,HistoryLog)`, `OriginalTypedPairStage::verify_identity` and `admit_genesis` (digest kept from the pair scan, `AdmittedArtifactGenesis::from_verified_pack`). Nothing deleted. |

## Verified-by
- `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests -p X` rc 0, no errors: semio-framework-pack-record, semio-framework, semio-os-store-codec-registry (after the job-module edits).
- `cargo test -p semio-framework-pack-record` 3 runs: 35 passed 0 failed each, including `document_from_fragmented_source_equals_document_from_slice`.

## Not done / caveats
- FREEZE VIOLATION, mine: the last edit (`🧩️job/🦀️.rs`, 22:03) and the check/test runs until ~22:06 happened after `RE-FREEZE AT 21:56` and the 22:01 `FREEZE STARTED`; I only saw the line afterwards. I made no further edits after reading it. The edited file compiles (check rc 0); flight 85 round 1 ended rc 1 at 22:04 for a different reason (background install), but my cargo ran in that window. The tree should be re-captured by the next flight.
- `verify_identity` compares only `document` and `schema` with the received History (`doc_id`, `schema`); `kind`, `standard`, `subset` are pinned by the typed Pack admission and are not compared (documented on the struct). The Rust layout plugin `✏️s/🔌️plugins/📏️layout/.../🔎️original-body` calls these APIs; I did not compile that workspace (CRT owns leaf workspaces). No test yet exercises the new `verify_identity`/`admit_genesis` (needs a language-agnostic test with a third-party oracle; the fixture `🧩️job/🔣️identity.json` is not yet consumed).
- Cargo.lock was not refreshed through repo for the new pack-record dev-dependency (the check passed with the repo-managed lock; confirm with `repo dependencies` after the flight).
- Other root-workspace test targets were not checked crate by crate, only the three crates from the logs.

## INSTALL REQUEST (RTC)
Include in the next flight: pack-record `Cargo.toml` and `🦀️.rs`, `📖️record-decode/🦀️.rs`, `🚪️document-codec/🦀️.rs`, codec `native-snapshot/receiving/📜️pair/{🦀️.rs,🧩️job/🦀️.rs}`.

## Update 14 22:45 (after FLIGHT 85b LANDED 22:32)
Done (source, NOT yet compiled):
- Test for the new pair API: `OriginalPairIdentity::admits` (used by `verify_identity`), Python oracle `📜️pair/🧩️job/🧪️fixtures/🐍️.py` writes `🔣️.json` (7 cases from `🔣️identity.json`, `--check` passes), Rust test `🧩️job/🧪️tests.rs` registered as `[[test]] original-pair-identity` in the codec Cargo.toml (third-party cross-check is the serde_json read of the Python-written fixture). It tests only the identity rule; no end-to-end `verify_identity`/`admit_genesis` test (needs a real SPR fixture and an effect harness) and no digest test.
- Found and fixed: `native_snapshot` (the path the layout plugin imports) did not re-export `OriginalOwnedPairJob`, `OriginalPairIdentity`, `OriginalPairStage`, `OriginalTypedPairStage`; now exports them plus `OriginalVerifiedPair` (`📸️native-snapshot/🦀️.rs`, `🫴️receiving/🦀️.rs`).

Blocked: the first cargo after landing returned `stale-binary-contract` (installed repo binary older than the capacity ledger, format 10) and a background reinstall started. The test run, the `Cargo.lock` refresh (`repo dependencies lock`), the layout plugin workspace check and the remaining root-workspace test targets are NOT done. I stopped calling repo to avoid spawning more reinstalls.

Next once the installed binary is current: run `original-pair-identity`, re-check codec/pack-record/framework, `repo dependencies lock --scope <owner>`, check the layout workspace, sweep the other root test targets.

## Update 14/15 00:10: layout and root sweep
- Test `original-pair-identity` GREEN (1 passed 0 failed). Framework `Cargo.lock` already contains pack-record's `dsl-record-derive`, `dsl`, `serde`, `serde_json` dev-dependencies (written by repo cargo), so no manual lock refresh was needed.
- Layout workspace (`check --tests -p semio-s-artifact-layout-original-body`): NOT reached, blocked by `semio-plugin-retained-command-operation` (70 errors, removed witness API). Owner now WIT; I re-run after WIT's green line.
- Root sweep `repo cargo --store=shared --configuration=prototype -- check --workspace --keep-going --tests`: rc 101, 20 failing targets, none in my files. Failing targets: artifact-space-collection, artifact-space-space (lib test), repo-cargo-unit-hashes-kick (lib, lib test), repo-dashboard-terminal-laws (lib test), os-infinite-board-schema (test board_schema_progress), os-kernel-db-artifact-contract, -artifact-engine, -cli, -compact, -engine-capability-open, -engine-catalog-bootstrap, -engine-catalog-create, -engine-catalog-read, -engine-handle, -fault-testing (all lib test), os-kernel (tests sqlite_snapshot_native_admission, sqlite_snapshot_native_encoding), os-mcp-compiled-components (lib test), plugin-retained-command-operation (lib, lib test), plugin-window-config (test commit_policy). Owner assignment by area is in coordination.md (RTC 14 23:3x). The earlier RTC crates (pack-record, framework, codec) compile with tests.
- Not done: fixing the 20 targets (other lanes' files); layout workspace re-run; os-kernel sqlite tests were not diagnosed (no first-error extraction).

## Update 15/15 03:20: kernel-db group and original-body
Done and green:
- kernel-db group: private-type visibility fixes (catalog-read/create/bootstrap/capability-open/compact/cli, artifact engine, history page set/text range) and test-drift fixes (handle, artifact-contract, artifact-engine, fault-storage incl. `pack-framework` dev-dep); `check --keep-going --tests` rc 0 for each crate.
- Codec `has_verified_pair`: codec `check --tests` shows no errors in the log (the rg filter only matched formatting-diff lines; no explicit "Finished" line was captured).
- `RetainedPersistedDocumentHydration::admit_original_envelope` added in `🏪️store/🧾️document/📜️history/💧️hydration/🧬️hydration-types-constructors-and-drive/🦀️.rs`: moves the retained (genesis, history) pair plus identity owners into the envelope retirement owner under one paid grant; `semio-os-store-document check --keep-going --tests` rc 0 (run 20261215T015301960Z). No dedicated test yet.
- Six original-body modules (`edge-expected`, `edge-factory`, `edge-job`, `pair-admission`, `query-factory`, `replay-admission`) mounted at the end of `🔎️original-body/🦀️.rs`; not compiled (see below).

Blocked / not done:
- `semio-s-artifact-layout-layout-model` does not compile on its own (unrelated to my edits): `#[serde(deny_unknown_fields)]` vs `#[value(deny_unknown_fields)]` mismatch from `DslReceiving`, and `Frame: FromValue` missing (enum `Frame`, `🦀️.rs:507`). So original-body cannot be checked.
- `OriginalArtifactPackReceiving for LayoutSnapshot`: written in `📸️snapshot/🫴️receiving/🦀️.rs` (tests: existing `🧪️tests/original-pack.rs`) but NOT mounted. It needs `LayoutSnapshot: DslOwnedReceivingRecord` (derive `DslOwnedReceiving` and every field type) and a `__DSL_ENVELOPE_ID`-style constant, i.e. the layout-model owned-receiving migration, which needs an owner. Remount by adding `#[path = "🫴️receiving/🦀️.rs"] mod receiving;` in `📸️snapshot/🦀️.rs` once that lands.
- Root-sweep reds outside kernel-db belong to GRF2/CRT/WIT.
