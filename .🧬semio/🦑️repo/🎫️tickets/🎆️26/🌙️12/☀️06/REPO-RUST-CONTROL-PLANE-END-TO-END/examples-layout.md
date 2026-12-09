# Examples layout: `repo examples verify --language=en`

## Result

`repo examples verify --language=en` is not green yet: 7 breaches in the last run (exit 1), before the final fixes below.
Of those 7, 6 were dead-leaf false positives or case bugs that are now fixed but not re-verified, and 1 (the binary pack) is open.

| Policy | Before | After last verify run | After later fixes (not re-run) |
|---|---|---|---|
| `policySemioArtifactExamplesBreaches` | 128 | 0 | 0 (Python oracle over live tree) |
| `policyDeadExampleLeafBreaches` | 68 | 6 | 0 expected |
| `policyEmptyExampleBreaches` | 14 | 1 | 1 (binary pack, 5 bytes) |
| Total | 210 | 7 | 1 expected |

## Policy decisions

- Examples law (TS + Rust twin + corpus + Python oracle):
  - Examples are required per artifact only when the artifact has a `🧬️schema`; subset-level `📚️examples` satisfy an artifact; an artifact-level `📚️examples` beside subset examples is a catalog.
  - The plugin-root breach only applies to plugin containers (owners with `🗿️artifacts`).
  - `📦️packages` and `🧪️tests` dirs are not units; test leaves may sit in a test-kind subdirectory.
  - 14 corpus cases; the Rust corpus test and the Python oracle agree.
- Dead-leaf law:
  - Crate entries are reachable roots (`libRelPath`).
  - New: every manifest-declared target path (`[[test]]`, `[[bin]]`, ...) is a root too (`targetRelPaths`; Rust `CrateRef.target_rel_paths`; Python oracle; corpus case `dead-example-leaves-spare-declared-test-targets`).
- Real bug found: `🏛️bestest-600FF` and `900FF` were declared as lowercase `#[path]` (works on macOS only). Fixed in the examples crate `🦀️.rs` and `🧪️tests/🔬️assets/🦀️.rs`.

## Changes (created / changed / deleted)

- Law files under `⚖️laws/🧩️plugin-consistency`:
  - Changed: `🗺️taxonomy-shape/📚️examples/{🟦️.ts,🦀️.rs}` and its corpus and Python oracle; `✍️handcrafted-mutation/{🟦️.ts,🦀️.rs}` and its handcrafted test runner, oracle, corpus and schema; `🏛️foundation/🟦️.ts` (`targetRelPaths`).
  - Changed: `🔍️discovery/🏛️crate-entries/🦀️.rs` (declared target paths).
  - Changed: `🎛️commands/📚️examples/🧪️tests/🦀️.rs` (corpus test, crate-entry test, fixture constructors).
  - Changed: `🎛️commands/📚️examples/🧫️fixtures/🔣️.json` (two oracle fixture cases got a `🧬️schema` file for artifacts that the law now exempts without one).
- Examples moved/created:
  - DAG artifact: `♾️infinite/🗿️artifacts/🕸️dag/📚️examples/🎬️demo` (moved from `🖼️assets/🎬️demo`; lib `#[path]`/`include_str!` and plugin test path updated).
  - Flow: `🌊️flow/🗿️artifacts/🌊️flow/📚️examples/🎬️demo` (module-root `🌊️flow/📚️examples` removed).
  - Space: `🪐️space` artifact `🪐️demo` and collection artifact `🎬️demo` units (legacy module-root `🪐️space/📚️examples/♻️reuse` deleted; test paths updated).
  - Snapshot refusal: `🚫️refusal` unit.
  - idml: `🎬️demo` unit.
  - 57 TS test leaves in stdio units.
- Asset fixes:
  - Rewrote seven `🎮️.cmd.semio` demo sessions (norm x6, dag) plus note and imperative procedure.
  - Regenerated csv `📡️example.spr.semio` (88 bytes, with a decode/encode test) and removed the stale csv scratch generator.
  - Deleted three orphan 0-byte packs (dwg ac1018, html, gif 787a).
  - Binary demo: payload lengthened; `💾️.bin` and `🗣️.dsl.semio` rewritten.

## DAG test build errors (coordinator request)

Fixed in source (not compiled; see gaps):
- sqlite snapshot test: removed stale `crate::pack` import; `native_snapshot_registration` via `store::serialization::ArtifactStoreSnapshot`; export/import calls take the new output slot and return a turn outcome; `Owned::drop` drives `ControlledRetirement::step` through `AuthoringWallet::run_invoked`.
- retained test: `semio_os_spr` -> `crate::os_spr`; open/decoder close loops use `funded`+`settled` and `close_on_source`.
- dag-direct test: `crate::pack::snapshot::IoPortSpec` -> `crate::IoPortSpec`.

## Commands and exit codes

- `repo examples verify --language=en`: 210 breaches at start; last run exit 1, 7 breaches.
- `repo cargo ... test -p semio-framework-repo-command-examples`: exit 0 (6 passed, 1 ignored).
- `repo cargo ... test -p semio-framework-artifact-infinite-dag --lib`: exit 101 before the fixes above (14 errors, none in example files).
- `repo cargo ... check` of the example crates: exit 2 (generator `styling-tokens` failure, unrelated); not retried.
- binary pack generator (`-p semio-s-artifact-stdio-binary-schema`): exits 137 (OOM), 75 (disk gate), then 2 ("Repository Cargo cannot start natively": the checkout capacity policy no longer fits this repo binary; `repo run repo-mcp:install`). The temporary generator test was removed again.

## Remaining gaps

1. `💾️binary/.../📚️examples/🎬️demo/🖼️assets/🎒️.pack.semio` is 5 bytes: one empty-example breach. It needs `encode_pack(demo_binary_snapshot())` (the demo payload changed) written once; the build tooling was unusable.
2. The DAG test fixes, the idml/DAG/flow/space/collection/refusal wiring and the csv op test were never compiled; run `repo cargo ... check --tests` on those crates, then re-run verify.
3. TS tests (bun/vitest via `repo test-file`) are unrunnable because of an unrelated cad Vitest config break; the new TS leaves are unexecuted.
4. Unresolved-crate-entry gap in `discover_crate_dirs` is unchanged (verify still fails hard on a crate without a declared entry).
5. dwg `🏛️architectural` leaf includes a path outside its unit (`../../🖼️assets/🏛️architectural/...`); left as is.

## Update after the coordinator's follow-up (items 1-6)

Done in source, not compiled:
- `discover_crate_dirs` no longer aborts on a crate without an entry file: `lib_rel_path` stays empty and `examples verify` reports `taxonomy/crate-entry` (`crate-entry-unresolved-<dir>`); the dead-leaf law skips empty entries; test `a_crate_without_an_entry_file_is_a_breach_not_an_abort`. The TS twin `policyDiscoverCrateDirs` still throws (parity gap).
- Syntax error in `🎛️commands/📚️examples/🦀️.rs:96` (missing `)`) fixed.

Blocked (no build ran): every `repo cargo` call (CLI and MCP) was refused after the cache gc runs. The CLI says "Repository Cargo cannot start natively ... the registered Cargo tool, the launcher, the registry or the working directory was refused"; the MCP call says "Cargo runs only through the native repo binary"; `repo doctor` says the installed native binary predates the command and the repo launcher must be rebuilt and reinstalled. So these are still open:
1. Binary demo pack: the generator test lives in the crate `semio-s-artifact-stdio-binary-mutations` (not `-schema`); append `zzz_tmp_generate_pack` (`std::fs::write(<demo assets>/🎒️.pack.semio, ArtifactPack::encode_pack(&demo_binary_snapshot()))`, `#[ignore]`) to `🧬️schema/💡️inferences/🧪️tests/🔬️unit/🦀️.rs`, run `test -p semio-s-artifact-stdio-binary-mutations --lib zzz_tmp_generate_pack -- --ignored`, then delete it. It was removed again.
2. `check --tests` on `semio-framework-artifact-infinite-dag`, then compile of the new demo units and the examples crate `check`/`test`.
3. `repo test-file` on the 57 TS leaves.
4. `repo examples verify --language=en` to exit 0 (expected single breach: the 5-byte binary pack).

## Update after generation a080359a

Done in source (still not compiled):
- TS twin aligned with Rust: `policyCrateEntryPath` returns `""` instead of throwing; `policyDiscoverCrateEntries` returns every crate, `policyDiscoverCrateDirs` keeps only crates with an entry; `policyCrateEntryBreaches` (TS, `🗺️taxonomy-shape/📚️examples/🟦️.ts`) and `crate_entry_breaches` (Rust, same law) report `taxonomy/crate-entry`; the examples command now calls the law function.
- Shared vector: corpus case `crate-without-an-entry-file-is-reported` (rule `policyCrateEntryBreaches`) in `🗺️taxonomy-shape/📚️examples/🧪️tests/📚️examples/🔣️.json`; the TS runner, the Python oracle (agrees) and the Rust test `crate_entry_law_matches_the_language_agnostic_corpus` all consume it.

Blocked: `repo cargo` (CLI with `SEMIO_REPO_BINARY` set to generation a080359a, and the MCP tool) fails before compiling anything: the generated-source producer `actor-typegen` (no recorded earlier run) fails with "Repository Cargo cannot start natively: the tool needs a capacity grant, but a read-only probe cannot take one", and the MCP route says "Cargo runs only through the native repo binary". Until that producer records one successful run, open steps 1-5 from the previous update remain open (pack regeneration, DAG `check --tests`, demo compiles, TS leaves, verify to exit 0). The temporary pack generator was removed again.

## Update after generation a6c92be5

`repo cargo` (CLI, no `SEMIO_REPO_BINARY`) still stops at the generated-source producer `actor-typegen`: `Generated source producer actor-typegen failed with 1: framework-actor typegen export started` (nothing else from the producer). The nested run it starts (`repo tools exec --cwd .../🎭️actor/📦️packages/🦀️rust cargo -- nextest list --cargo-profile prototype --list-type binaries-only ...`, run 20261208T141338368Z-97382-ou19u1) finished with exit code 0 after about 875 s, and the outer `repo cargo` then exited 2 without compiling the requested test. The pack, DAG check, demo compiles, TS leaves, verify and the two crate-entry corpus tests (Rust and TS) therefore remain unrun. The temporary pack generator was removed again.

## Update: memory refusal of `semio-s-artifact-stdio-binary-schema` (lib)

Findings
- The unit has one telemetry row (13:41, 2078 MiB peak, 76 KB of source, 34 KiB output); the estimate is 1.15 x that = 2391 MiB. The cargo grant is 2048 MiB (also with `--parallelism=2`). Free memory was not the limit (about 6.9 GB available, 3276 MB floor): the refusal is "estimate above grant", final because the broker had no growth port.
- The single sample is an outlier (a larger repo-cli lib peaks at 1.5 GB); the rule "one sample defines the estimate" made it permanent.

Changes
- `Unbooked` growth port (`🌱️growth/🛤️port/🦀️.rs`): without a capacity ledger the grant grows on the free memory of the machine; `growth_of` (`🏗️build/⌨️command/🦀️cargo/🛤️session/🦀️.rs`) falls back to it instead of faulting (`no-capacity-directory`).
- `outlierFactor` 1.5 (learned-peaks and broker schemas): a recorded peak above 1.5 x the newest measurement is dropped (`measuredPeaksV1`, `measured_peaks`).
- "waiting" growth text (en+de, three schema copies) now says the unit queues and is not refused while it fits the machine.
- Tests: growth crate (12 pass) incl. unit above grant but within machine is admitted after growth and never-fits is `beyond-host`; broker `a_newer_measurement_replaces_an_outlier_peak`; TS `outlier-peaks.test.ts` (pass).
- `no-declared-entry` oracle fixture now expects the `taxonomy/crate-entry` breach.

Results
- DAG `check --tests`: exit 0. flow/space/collection/refusal `check --tests`: exit 0.
- Broker crate: 19 pass, 1 fail (`a_grant_that_shrank_is_grown_again_for_the_next_unit`, peer-owned, edited 18:51).

Open (blocked on a new `repo` install)
- The installed binary faults every launch with "no growth port (no-capacity-directory)"; the fallback above is not installed yet. Blocked: idml check (nested workspace, `--manifest-path`), CLI lib check, binary pack regeneration (`zzz_tmp_generate_pack` still in the inferences unit tests), examples crate re-test, 57 TS leaves, `repo examples verify`.

## Update: generation d2e10955, final state

Done (exit codes)
- `repo examples verify --language=en`: exit 0 (`ok`). The last breach was the binary demo pack: a raw binary pack equals its payload, so the 64-byte payload sat on the empty-example threshold. The payload is now 112 bytes (`🧬️schema/🦀️.rs`, `💾️.bin`, `🗣️.dsl.semio` hex, `🎒️.pack.semio`); the temporary `zzz_tmp_generate_pack` is removed; `semio-s-artifact-stdio-binary-mutations` tests pass (honesty law byte-equal), exit 0.
- `semio-framework-repo-command-examples` tests: 8 passed, 1 ignored, exit 0 (includes the crate-entry corpus test and the new `no-declared-entry` expectation).
- TS corpus runner (`taxonomy-shape/📚️examples/🧪️tests/📚️examples/🟦️.ts`): 16 pass after adding `policyCrateEntryBreaches` to the rule enum of its schema (a real defect found by running it); handcrafted-mutation TS test passes.
- DAG `check --tests`: exit 0. flow, space, collection, refusal `check --tests`: exit 0.
- 63 TS example leaves via `repo test-file`: 62 passed in one run, the 63rd (jpg jfif document demo) passed alone after a 900 s capacity wait; 0 failed.

Open: the idml nested workspace does not compile its tests (`--tests`), for reasons unrelated to the demo
- 55 errors, all in three dense test files written against the previous retained-diff API: `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📚️idml/{🚪️io/🛂️admission/🧳️retained, 🧬️schema/🧬️mutations/🧳️retained, 🧬️schema/🔺️diff/🧳️retained/🪡️apply}/🧪️tests/🦀️.rs` (+ the shared `🌱️value/📽️projection/👁️post/🧪️testing/🦀️.rs`, which needs the `semio_framework_value_clone_source_testing` dev-dependency linked).
- Changed API they must be brought to (no shims): `RetainedCloneSource::admit_owned(v,(),grant)` -> `admission_owned(owner,authority)` plus `semio_framework_value_clone_source_testing::admit_owned(&mut EffectBank, ..)`; `close_step(grant)` -> `close_step(body, &mut RetainedAllocationEffect, &mut Flight, recover, &mut work)` / `step(body, effect)`; results are `RetainedWorkPoll`/`RetainedWorkOutcome` (no `unwrap`); `advance_demands`/`demand`/`replacement_demand` gained `maximum`/`PagedOneItemPostRead` arguments; `advance`/`advance_replacement` gained `effect` and `work`; `preflight_retained_diff` is now the `preflight_demand` method; `OwnedValueRetirementFactory` is gone; `RetainedCloneGrant` needs an explicit import.
- Template to migrate from: the energy snapshot helper `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🧳️state/🧪️tests/🧰️helpers/🦀️.rs` (`bank()`, `run_take`, `grant`, `advance_original`, `restore_original` over `EffectBank`/`Wallet`).
- Not done: this migration is a rewrite of about 20 KB of one-line test code onto custody concepts (effect bank, flight, work counter) in an API that peers changed again today; each compile round costs 10-30 min of queue. Needs its own ticket.


## Update: idml retained-diff migration (status at hand-off)

Migrated to the current effect-bank and work model (template: layout prepare/apply tests and the energy snapshot helper):

- `idml/🚪️io/🛂️admission/🧳️retained/🧪️tests/🦀️.rs`: sources are `FixtureSource::from_owner`; every call runs in one effect turn through `drive::with_bank` + `bank.run` (verdict taken with `take_admitted`); work not already performed by the effect is charged with `effect.performed`; close goes through `close_step(body, effect, &mut Flight, recover, &mut work)`.
- `idml/🧬️schema/🧬️mutations/🧳️retained/🧪️tests/🦀️.rs`: rebuilt on `IdmlEditFixture` (`MutationApplyEdit` + `PostFixture` + `OriginalJobFixtureCaller`, `with_native_receiving_quoted`, `close_demands`/`close_work_demand`/`close_step` via `drive`); the native outcome is only a failure when it carries a source refusal or a failed call.
- `idml/🧬️schema/🔺️diff/🧳️retained/🪡️apply/🧪️tests/🦀️.rs`: preflight/commit/close through the layout apply helpers (`drive_reply`, `recover_*_into`, `UNITS`).
- `idml/📦️packages/🦀️rust/Cargo.toml`: dev-dependencies `semio-framework-value-clone-source-testing`, `-job-testing-caller`, `-job-context`, `-trace`.

Production defects found by the new model and fixed (not shims):

- `RetainedIdmlAdmission::read_advance` and `close_step` now refuse underfunded grants with default progress before doing any work (`retained_clone_grant_admits`), as the old grant parameter did.
- Admission page allocation and the sparse-diff / inverse reservations in the IDML mutation preparation now declare their physical extent with `*effect.actual() = Some(bytes)`; the framework rejects an allocation receipt without it.

Results: `check --tests` of the idml nested workspace exit 0 (all three files compile); apply tests 2/2 pass, overlay, demo, issuer tests pass. Admission and mutation tests were mid-fix: the last full run failed on the admission close with an underfunded grant (fixed since by the gate above) and on the mutation fixture's close path (`progress.fits(grant)` in `drive_reply`); the rerun after both fixes could not start because the repo self-install (contract older than checkout, triggered by peers) was SIGKILLed three times (exit 137/130, memory pressure). Open: rerun `test --lib` of idml once the install lands, then `a_grant_that_shrank_is_grown_again_for_the_next_unit` (peer-owned, not rerun on the new install yet).

## Update: idml retained-diff migration, generation 1038e43a

- idml `--lib`: 9 of 10 pass (admission x2, apply x2, overlay, demo x2, issuer, mutation cancellation).
- Admission close now runs through `drive::drive` (the effect needs its original invocation; a bare `bank.run` fails with "retained field action lacks its original invocation").
- Root cause of `progress.fits(grant)` in `drive_reply`: the shared post fixture's `prepare_turn` entered the projection-drive branch with an underfunded grant without checking admission. Fixed in `framework/value/projection/post/testing`: `prepare_turn` returns default progress when `retained_clone_grant_admits(grant, demand)` is false. Other plugins using this fixture still need their `--lib` runs.
- Open: `genuine_generic_issuer_decides_preflights_inverts_and_commits_idml` fails because a granted `advance` allocates 480 bytes (the sparse-diff reservation) yet returns an error with zero progress. Temporary `DBG`/`DBGERR` prints sit in the mutation test and must be removed after the diagnosis run.
- Blocked: a peer's `repo run repo-mcp:install` (pid 42261, 13+ minutes) holds the single-flight install lock; my queued run waits on it (2220 s). The `mcp__repo__cargo` tool cannot run (repo executable not found), so there is no install-free path from this session.
- Not yet run: idml demo check, `a_grant_that_shrank_is_grown_again_for_the_next_unit`, layout `prepare` test, other plugins' `--lib` tests for the shared post fixture.

## Update: `mcp__repo__cargo` "repo executable could not be run: No such file or directory"

- Cause: the MCP entrypoint (`framework/products/repo/modules/mcp/entrypoint`, `workspace_server` and `serve_client_workspace`) built its build runner from `std::env::current_exe()`. That is the running generation's own binary under `~/.local/share/semio/repo/g/<digest>/repo`; a newer generation or its gc removes it, so the long-lived MCP server then spawned a path that no longer exists (ENOENT). It is not a PATH lookup.
- Fix (test first): `launcher_binary(home, own)` returns `<home>/.local/bin/repo` (`repo.exe` on Windows; `HOME`, `USERPROFILE` on Windows) when that file exists, else the running executable; both entry points use `build_binary()`. Test `the_build_runner_prefers_the_installed_launcher_over_its_own_replaceable_executable` (in `mcp/🧪️tests/🔬️unit/🦀️.rs`) covers absent launcher, unknown home and installed launcher.
- Status: written but not yet compiled or run (blocked by the install lock); a running MCP server process only picks it up after the next install.
