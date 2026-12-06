ready to land: the 24-stage host-capacity chain plus MM1h3 compiles and its Rust tests pass; the proof found no Rust compile error, only precheck-invisible chain conflicts, and those are restaged (MM1a4 MM1e6 MM1c-b4 HR2e MM1g-b3 MM1h2c MM1h3b). The precheck prints OK for every one of the 25 chain lines. Not ready: MM1g-b3 still conflicts with SA1g on the cargo launcher (SA1g's fault, see Findings).

# RC1 (12/05): compile and test proof of the host-capacity chain

## Overlay and method
- One overlay `~/.l-RC1` (clone of live `🧰️framework`, `✏️s`, root manifests; deleted at the end, with its target dirs and fixtures). Content: live + the stages in flight (B023046/B040812: WC1, LND/L2 and RM1 were skipped as stale against live, as ST1 does for a flight stage that no longer applies) + every chain stage and all of its `after` ancestors (53 stages) in landing order, 3-way merge per file (`git merge-file`; a conflicting hunk takes the stage side, JSON conflicts of non-chain ancestors take the union). Tools: `/Users/ueli/semio-wave-sp/1205/RC1/tools/compose.py`, `apply.py`.
- Rust: pinned nightly-2026-07-20 cargo, private target dir, `CARGO_BUILD_RUSTC` set, empty `CARGO_BUILD_RUSTC_WRAPPER`, `--offline`, nice 15, one cargo at a time.
- Overlay-only noise removed from the composition: RP1c's `catalog.json` rows (its mcp asset is in no queued stage, so the mcp build script refuses the catalogue). Not a chain defect.

## Crates compiled
- `semio-framework-repo-cli`: `cargo check --lib --bins --tests` clean, 0 errors; it contains 23 of the 25 chain `.rs` files (decision, queue, lend, backfill, liveness, wait-facts, exclusive-key test, gate status, command and status, sections, scheduler snapshot/store/command, shared-worktree daemons, agent-sessions). Also `cargo build --bin repo` for the native binary.
- `semio-build-scheduler` (admission, MM1c-b3 `.rs`, standalone workspace): `cargo check --tests` clean; `cargo test` 22/22.
- `semio-plugin-reactor-lifecycle` belongs to the flight stage H388f4c, not to the chain (compiled inside the closure; no chain file).
- After MM1h2b's fix the chain files give no compiler warning.

## Errors found and fixed
Rust compile errors: none. Defects the proof found, each fixed in the stage that introduced it (id bumped, every `after` rewritten, successors' same-path files rebased, atomic queue write after a re-read, no stage in flight touched):
1. **MM1h2b**: `command/🦀️.rs` carried the `let json=match request{Request::Yield…}` line twice (the stage added the early copy and left the old one; unused-variable warning). Removed the later copy. MM1h2b -> MM1h2c, MM1h3 -> MM1h3b (its file rebased on the new tree).
2. **MM1h2b schema conflict**: the status `schema/🔣️.json` of MM1h2b (base MM1f2c) conflicts with HR2b2d at land (both add `generations` next to MM1h2b's `queue`); the precheck cannot see it because HR2b2d is only a transitive ancestor. Base of that file is now HR2b2d's tree (identical hunks merge).
3. **MM1a3** (precheck not OK): live moved `sampling/🟦️.ts` (`HostSamplingPolicyV1`, `SAMPLING_POLICY`), the stage rewrote the same functions. Hand-merged: the stage's observation API on live's sampling policy (no `buildPolicy`, no `readHostCapacityPolicyV1`). Sampling tests 14/14 afterwards (in the unmerged overlay `readHostCapacityPolicyV1 is not defined` was a run-time error).
4. **Admission broker conflicts hidden from the precheck**: MM1a3 vs MM2c2/A2f (options type: `invocations`, `refresh`, `refreshPolicy`), then MM1e5 vs MM1c-b3 (both change `Entry`, `startAdmissionBrokerV1` options and the wait path from the same MM1a3 base). Rebuilt the cumulative admission file in landing order (word-level merge, 0 conflicts) and rebased the chain: MM1a3 -> MM1a4 (after +MM2c2, base = MM2c2 tree), MM1e5 -> MM1e6, MM1c-b3 -> MM1c-b4, HR2d -> HR2e, MM1g-b2 -> MM1g-b3 (each base is its predecessor's new tree). Admission tests 5+2+2+5 pass and the native-build crate 22/22.

## Tests
- Rust, `semio_framework_repo_cli` lib, 132 tests with the chain (live files alone: 104): 126 pass, 6 fail. All 6 fail on live files alone too or are catalogue noise, none is caused by a chain file: baseline failures `atomic_write::exact_replacement`, `document_tests`, `test_selection_tests`, `ticket_read_tests`, `scheduler::tick::pause_tests::extra_planning_admission_matches_scenarios` (5, identical with the chain reverted to live); `help::native_help_matches_every_catalogue_snapshot` fails only because the union merge of non-chain ancestors (N3e/JH1b help fixtures) duplicates option lines. The `entrypoint` vector test fails until JH2c (the `job` verb fixture) is in the overlay and passes with it. The 28 tests the chain adds (host_capacity decision/backfill/exclusive-key/liveness/wait-facts, helper daemons) all pass.
- MM1h native-vs-TS status test (RS35 skipped 4 of 5): with the native `repo` built from the overlay (`SEMIO_NATIVE_CAPACITY_CLI`), **5/5 pass, 71 expects** (before: 1 pass, 4 skipped). Run with `--timeout 120000` and the pinned python 3.14.4.
- TS, 69 chain test files one by one: 559 pass, 1 fail, plus one file that hangs. Both are the same on live files alone (pre-existing, not the chain): `host-capacity/🧪️tests/🚦️native-cargo-grant` (wait wording of the typed gate line) and `🧮️arguments` (first vector fails, then the wait-control test hangs with dangling children). Run together in one process, `🪢️ancestors` also fails (`wait.anonymous`), alone it passes 9/9: cross-file state leak, the gate-test clash lane FX10 owns.

## Findings for others
- **MM1g-b3 vs SA1g (open)**: both change `cargo/🚪️launcher/🟦️.ts` from the live base; SA1g's tree re-adds the `preflight` request kind that live removed, so MM1g-b3's compile phase mark conflicts with it. SA1g must drop the preflight lines (its precheck is `chain-conflict` on help too); MM1g-b3 stays precheck OK because both share the live base.
- Non-chain ancestors that do not apply cleanly in the chain: N3e/SA1g (help fixture), JH1b (operations catalogue, requires, schema; stale base), H445A0j (land batch), H445Bd, N4b2 (cargo), PN1d, FO1c, TC1j. Not touched.
- The precheck only sees a base equal to a predecessor's tree; two stages from the same live base with the other only in `after` (MM1a3/A2f, MM1e5/MM1c-b3, HR2b2d/MM1f2c, MM1g-b2/SA1g) are invisible to it. `repo stage chain` (ST1) finds them.
- H461f and JH2a4 were not edited (FX10 had not bumped them; no `result-FX10.md`); only the `after` columns of other lines were rewritten.
- Not run: stage-restricted `tsc` of the restaged admission and sampling files (tests pass), cargo clippy, clean-arch `--release`.

## Queue effect
Renamed: MM1a3>MM1a4, MM1e5>MM1e6, MM1c-b3>MM1c-b4, HR2d>HR2e, MM1g-b2>MM1g-b3, MM1h2b>MM1h2c, MM1h3>MM1h3b; MM1a4 now also `after` MM2c2. Precheck (`queue.txt 200 train.log`) at 06:48: every chain line OK; remaining non-OK lines are not in the chain (SA1g, N3e, F2*, RT1e, FX5b).
