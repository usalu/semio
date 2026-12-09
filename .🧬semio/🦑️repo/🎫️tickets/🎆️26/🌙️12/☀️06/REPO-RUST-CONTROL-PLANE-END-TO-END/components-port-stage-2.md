# Components Port Stage 2: the Cargo Component Pass

Status: partial. The pure decisions and a real `ComponentPass` are ported and tested against TS vectors. The real end-to-end build, the digest comparison with the TS driver, the wiring of `repo components` and the TS deletions are NOT done (reasons below). Nothing is faked.

## Ported

New crate `semio-native-build-component-pass` at `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/📦️packages/🦀️rust` (modules in `🧩️component-pass/🧾️messages`, `💾️storage-gate`, `🏃️cargo-pass`, `🧯️warden-retry/🦀️.rs`, tests in `🧪️tests`). Depends on the stage 1 crate D for `ComponentPass`, `Pass`, `Plan`.

- messages: `pass_args`, `unit_graph_args`, `component_artifact`, `reused_units`, `job_worker_budget`, `announced_run_identity`, `announced_unit_identity`, `package_directory`, `reclaimable_pass_files`.
- warden: `cargo_warden_cancels`, `cargo_planning_warden_cancels`, `component_pass_warden_cancel`, `component_pass_replay_stages`, `stage_killed_by_signal`, `component_stage_replay`.
- storage gate: charge, `storage_gate`, grow decision, mount headrooms, lane and runtime shortfall device, storage floor, R-7 quantile, learned batch bytes, batch additions, credit of present bytes. Policy constants are read from the storage gate schema.
- `CargoPass` (implements D's `ComponentPass`): storage gate admission, progress lines (en/de), cancellation, retry of an attempt the warden cancelled (bounded attempts, owned-cancel classification from the vectors), artifact collection, refusal when a package has no component, failure text with the diagnostics tail.
- Ports: `CargoLauncher` (production: `RepoCargoLauncher`, which runs `repo cargo --store --configuration -- build ...`, so admission, capacity grant, jobserver and warden stay the repo session's own; streams stdout lines, kills on cancel, reads the exit signal) and `Host` (clock, warden cancel records, headroom, running passes).

Not ported: unit graph batching and history (`componentBatchesV1`, `admitNativeBuildUpfrontV1`), provenance, stage cache, job slots, failure churn, the cargo profile selector rendering (see below), and the TS storage retry loops (`retryComponentBuildStorageV1`, `admitPassStorageV1`: they poll and wait; the Rust pass refuses instead).

## Vectors and oracle

`components-port-stage-2-oracle.ts` (ticket folder) runs the TS functions and writes `🧩️component-pass/🧪️tests/🧫️fixtures/🔣️rust-pass.json` (about 150 KB, 24 sections: pass args, artifact messages, warden classification grids, storage gate, grow, shortfalls, ledger, reclaim). Generate exit 0; `--check` exit 0 (`same pass`).

## Tests

`repo cargo --store=shared --configuration=prototype -- test -p semio-native-build-component-pass`: exit 0, 15 passed (first failures were test bugs: a wrong relative schema path in the gate and a retry scenario using the wrong host; both fixed). One further test, `one_real_plugin_builds_through_the_rust_pass_and_its_component_is_digested`, is `#[ignore]`d and runs with `-- --ignored`.

## Real end-to-end attempt

The ignored test discovers the real repository with D, plans the `dag` plugin (prototype), and runs the Rust pass through the real `repo cargo` session. Result: the pass was admitted, got a lane, updated the index and downloaded crates, then cargo refused: `error: profile 'prototype' is not defined` (exit 101, reported by the pass with the diagnostics tail). The TS driver does not pass `--profile prototype` bare: it renders the cargo profile selector table (`appendCargoProfileSelectorsV1` / the profile policy plan in `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile`) into `--config profile.<mode>.*` arguments and adds `build.build-dir` (`cargoConfigurationArgumentsV1`). That rendering is not in Rust yet, so no component was produced and there is NO digest comparison with the TS driver.

## Wiring and deletion

Not done. `repo components iterate` and `describe` still run the TS driver; no TS module lost its last caller, so none was deleted.

## Files

Created: the crate above (`Cargo.toml`, `📋️project.json`, `🦀️.rs`, `🧾️messages`, `💾️storage-gate`, `🏃️cargo-pass`, `🧯️warden-retry/🦀️.rs`, `🧪️tests/🦀️.rs`, fixture `🔣️rust-pass.json`), the oracle, this report.
Changed: `Cargo.toml` and `🧰️framework/Cargo.toml` (member), `📋️build-owners.json` (owner).
Deleted: none.

## Next

1. Port the cargo profile selector rendering and `cargoConfigurationArgumentsV1` (vectors from TS), pass them in `CargoPass`; rerun the ignored E2E.
2. Build the same plugin through the TS driver (`repo components iterate dag`) and compare the component digest with the Rust pass.
3. Only then wire `repo components iterate/describe` and delete the TS modules whose last caller is gone.
4. Port batching, provenance, stage cache and the waiting storage retry.

## Update 4: E2E state after the install (generation 35c899ae)

- `repo cargo ... test -p semio-repo-build-profile -p semio-native-build-component-pass`: 11 and 15 tests pass. `repo tools exec bun -- test ./…/💰️budget/🧪️tests/🟦️.ts`: 14 pass, 0 fail (the earlier failure was the test asserting English text where `refuseBuildV1` now yields the catalog wire form `graph.unknown-canonical-build-owner`; the assertion now matches the key).
- `repo cargo --configuration=prototype` now selects its own profile and refuses `--profile` and `profile.prototype.*` selectors (the dev profile is the prototype one). `CargoPass` therefore asks the launcher (`CargoLauncher::configuration`): a session launcher gets neither `--profile` nor selectors, only the build-dir configuration when `Limits.build_directory` is set (empty = the managed lane owns it). A launcher without a session (scripted tests) still gets `--profile` and the rendered selectors.
- `GeneratedSources` calls the native generated-source runner before cargo; the session runs it again as an up-to-date no-op.
- Shared-tree incident: my `CargoPass`/test edits were silently reverted once between runs (last-writer-wins) and reapplied; the opt-in `SEMIO_PASS_TRACE` prints the launch arguments.
- E2E tree: the first runs wrote `.cache/rust-pass-e2e` (32 GiB, unmanaged). Deleted. The E2E now sets no target/build directory (managed lane) and keeps only the generated-source records in a temp dir removed by a drop guard.
- E2E result: not green. With correct arguments the `dag` wasm build started in the managed lane (generated sources ran), but the outer run was terminated with exit 143 after about 58 minutes (previous attempts: 143 after ~20 min, 130). No component was produced, so there is no Rust digest and no comparison against the TS driver. Wiring of `repo components iterate|describe` and the TS deletions did not happen, as ordered (only on matching digests).
- The TS reference `repo components iterate dag` previously stopped at the project budget (exit 75); with the aggregate budget row it was not rerun.

## Update 5: the unexplained SIGTERM (cause found)

Evidence (host capacity cache `~/Library/Caches/semio/host-capacity`):
- Run `20261208T173838661Z-20382-mptrd5` (`repo tools exec cargo -- test -p semio-native-build-component-pass …`), exit 143 after 58.7 min; its `run.json` has no reason.
- `stop-requests/1796755031653-77086-0.json` (7 s before the run ended), issued by the host warden (pid 77086): `warden-cancel 19639.4a319a35 danger/compressed-ceiling local-unit root 19639 owned 11342/19779 MB share 5734 bp`, signal SIGTERM.
- `warden/cancelled/19639.4a319a35.json`: the cancelled process is the `rustc --crate-name semio_hub_dag_component … --crate-type cdylib` of the dag component, 7112 MB resident against a grant of 6144 MB, reason `danger`; its ancestor chain contains my run (pid 20382), so the whole `repo cargo test` run ended with 143.
- The host has 16 GB; other agents' processes hold most of it, the compressed memory ceiling was in danger.

Cause: a legitimate build whose final `rustc` exceeds its declared memory grant by 16 % while the host is in danger is cancelled by the warden by policy, and the run that owned it ends with a bare 143. Two defects follow, neither in the component pass:
1. The grant of 6144 MB for the dag component rustc is below its observed 7112 MB (the grant comes from the learned estimates in `host-capacity/estimates.json` / `cargo-units`); the estimate must learn the cdylib link unit of a hub component (or the profile must use less memory: the TS driver built it with the component profile, the session now builds it with dev settings and line-table debuginfo).
2. The ancestor run prints no death note: `ownedDeathNoteV1` (🎛️owned-execution/🪦️death-note) has a `diedWarden` text with alarm, action, reason and trigger in both languages, but the terminated `repo tools exec cargo` run never reaches it, and `run.json` records no terminator. The run record should carry the warden alarm id and text (en+de).

Not changed: both items belong to the capacity/warden owner (estimates and run records); I did not edit warden code or estimates. Also open: through `repo cargo --configuration=prototype` the session derives the profile from the command words, so for digest equality with the TS driver (component profile: opt-level s, thin LTO or lean per compositions) the session must derive the compositions from `-p` (`selected_compositions` in the profile crate does this).

## Update 6: the two defects owned by this stage (written, not yet compiled)

Status: code and tests are written; none of it has compiled or run yet because the installed `repo` binary (generation c20919df) refuses every `repo cargo` build with "memory broker has no growth port (no-capacity-directory)". The retry loop is stopped on the coordinator's order; verification resumes when the new generation is installed.

### Defect 1: silent warden kill
- The owning run now closes its record with a `terminator` object in `run.json` (`by`, `alarm`, `pid`, `kind`, `owner`, `megabytes`, `grantMegabytes`, `reason`, `trigger`, `atMs`) and prints and logs the en+de note (process, usage, grant, pressure policy, alarm text).
- Source of truth: the warden cancel record (`warden/cancelled/<id>.json`) whose `ancestors` contain the run's pid and whose `atMs` is not before the run start; trigger and words come from the alarm of the same id in `warden/alarms.jsonl`.
- Files: `🧰️framework/🔨️modules/🏃️process/🏗️build/📜️run-record/🪦️warden-note/🦀️.rs` (new), `.../📜️run-record/🦀️.rs` (`settle` / `settle_in`), `.../🧬️schema/🔣️.json` (`hostCapacity` policy, `run.warden-cancelled` message, `terminator` in `Record`).
- Test: `a_warden_cancel_below_the_run_is_noted_in_both_languages_and_recorded` (fake cancel and alarm in a temp host directory; an unrelated cancel and a run with exit 0 stay quiet).

### Defect 2: component profile in the session
- `semio-repo-build-profile`: `session_selectors` (prototype -> `profile.dev.*` without `inherits`, release unchanged) and `append_profile_selectors`; test compares against all TS render vectors.
- `repo cargo` request crate: `component_profile(root, configuration, words)` renders the selectors for `--target wasm32-*` with exact `-p` packages owned by one registered workspace (`package_manifest::workspace_owner`); other builds keep their words. Called in the session `run()` after `profiled`. Message `profileSelectors` (en+de) for refusals.
- Test: `a_component_build_selects_the_component_profile_the_typescript_driver_selected`, built from the TS render vectors for both modes.

### Still open
- Compile and run: `semio-framework-repo-cli` (`warden_cancel`), `semio-repo-build-profile`, `semio-framework-repo-cargo-request`.
- Rerun the `dag` E2E, compare digests with TS, wire `repo components iterate|describe` and delete TS only on a match.
