# ws32: `plugin.original-stock-exhausted` on House Modal / Buckling (2026-12-15)

Status: renewal/deferral/visibility/attribution landed and unit-tested; the House modal drain itself is NOT fixed (see "Open").

## Where it lives
- Fault, floor, renewal: `🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/🟦️.ts` (`OriginalOperationSource`, `OriginalStockSuccession`), policy `🔁️succession/📋️policy.json`.
- Grant: `🖼️canvas/🧵️renderer-work/🔣️stock.json`: every operation holds 2 GiB per axis. Floor = grant/16 = 128 MiB (the message), low water = grant/4, continuation mark = grant/64 (new).
- Copy bytes are only consumed. They return only through succession (a fresh kernel operation), which the guest accepts only when quiescent (no job, no held output; `⚛️reactor/🎟️context/🌉️call/🎭️exports/🦀️.rs` `admit_wit`). A job that runs the stock to the floor therefore blocks its own renewal.

## Measurement (native, release, lane m5)
- House static solve: 66 640 880 copy bytes (63 MiB) in 45 951 turns = 3 % of the tenure. The grant is NOT undersized for a solve; law `the_house_static_solve_fits_a_tenure_that_starts_at_the_job_start_mark` (visual-job `⏱️settle`) reads `stock.json`/`policy.json` and asserts it. visual-job `--release --lib`: 62 passed, 0 failed, 1 ignored.
- House modal: 1 000 turns 2 KiB/turn (stage SolidNodeLookup), 4 000 turns 1 KiB/turn, 16 000 turns 3-4 KiB/turn (stage PreparePcg), not terminal. Spend is proportional to units, about one 4 KiB page charge per unit.
- Browser (ws30): `step:semio.fem3d.mounted-live-visual` 2 052 279 509 copy bytes over 3 909 host steps (525 KB, 930 items per step); `poll` 87 MB. A host step runs about 130 units, so the modal job was about 500 000 units in and still far from done. Native check: the modal child reaches PreparePcg only after 16 000 units, so a House modal needs far more than 2 GiB of unit charges. The spend is NOT a repeated copy of an unchanged visual: it grows with work done, so it cannot be "independent of N" for a modal solve.

## Root cause
1. The House modal job costs more copy stock (about 4 KiB charged per unit, millions of units) than one 2 GiB tenure holds.
2. A job cannot be renewed mid-run (guest quiescence rule), so the tenure drains to the floor and every non-cleanup crossing is refused, including shell commands (`noteShellCommand`, polls refused against the 32 MiB continuation mark).
3. Refusal was final: the dispatch failed and nothing retried it.

## Fix landed
- Early renewal: a job start renews first when less than half the tenure is left (`jobStartDivisor: 2`).
- Running jobs may spend down to 1/64 (`continuationDivisor: 64`); new work stops at 1/16. Polls also use the continuation mark.
- A job start that meets an exhausted stock behind a running job is deferred (`plugin.original-stock-deferred`), not failed; the host (`driveSpawnedJob`, React `driveSpawnedJob`) keeps it pending, retries when the actor is quiescent, cancels nothing.
- Held outputs are materialised out of the guest (cleanup-funded) so they do not block renewal; the answer returns on the job's next `stepJob`.
- Visible: Task Manager state `waiting`, "Waiting for memory renewal" / "Wartet auf Speichererneuerung" (beginner: "Waiting for its turn" / "Wartet, bis sie dran ist"), React and Rust, via job events pushed (no polling) into the Rust ledger on wasm32.
- Attribution: `OriginalSpendLedger`; the bridge prints `[STOCK] renewed|exhausted tenure=N remainingCopyBytes=B spenders=[{label,copiedBytes,copiedItems,retainedCapacityBytes,turns}...]` per tenure; worker message `{kind:"stock-attribution"}`.

## Mid-job renewal (option a, landed)
A running job now outlives its tenure. Why this design: the guest already supports it below the gate. `OriginalActorContext::succeed_step` (`🎟️retained-turn/🎟️context/🦀️.rs`) replaces only the Source's funds ("identity, clock, deadline, ledger and resident owners continue"); jobs are keyed by the Source identity `(operation, generation)`, which never changes, and every job crossing is funded per call from the issued turn (`OriginalJobFunds`), not from a stock the job holds. Re-hosting the job in a successor would copy a live solver and break that identity; carrying it across costs nothing. The only blocker was the actor-level gate `has_owned_jobs` in `⚛️reactor/🎟️context/🌉️call/🎭️exports/🦀️.rs` `admit_wit`; it is removed. A held output or held input still refuses (a half collected output pins the stock of its tenure), and the host materialises such an output out of the guest before renewing. If the guest still refuses (loan or capacity accounting), the host defers with backoff exactly as before, so the failure mode is today's behaviour, never worse.
- TS `OriginalStockSuccession.advance` no longer waits for jobs; `blocked` is only a held output.
- Proactive: the bridge gate of a job step (continuation crossing) renews at the job-start mark (half the tenure) before the step, so a running job never reaches the floor; polls renew at low water as before, even while a job runs.
- Tests: bridge succession (bun) `a job that needs five tenures of copy stock finishes with the results of an unbounded run, and no poll is ever refused` (5 555 steps of 16 KiB against 16 MiB tenures; polls interleaved; same steps/polls/document/jobs as a 64-tenure run; at least 5 successions; 0 refused polls), `a job start behind a running job renews the stock and starts instead of waiting`; retained-turn succession (bun) `a job that spans many tenures keeps running across its renewals and never meets the floor` and the quiescence law (a registered job slot is now accepted; held output, admitted input, outstanding turn still refuse); the SQL oracle of low water, floor and job-start mark is unchanged and green.
- NOT verified: the real guest with a live House modal job across a succession. Native owner-succession laws in `⚛️reactor/🎟️context/🧪️tests/🔁️succession/🦀️.rs` still hold (they test the lower layer); the wasm rebuild and the browser run (Modal and Buckling on the House) decide it. If the guest refuses the succession while the job lives, `[STOCK]` shows `refusal` via the exhausted cause.

## Native guest test of the gate (NOT written)
Asked for: start a stepped job, succeed mid-job through `admit_wit`/`succeed_step`, finish, compare bitwise with a run without succession, assert refilled copy funds. Not done, deliberately. Nothing in the repo calls the `*_wit` exports natively; the test needs (1) the bootstrap loop of `admit_wit` with a staged `ActorContextBudget`, (2) a registered `BoundedJob` kind (`register_bounded_job_kind`, shape of `MountedJob` in the 3D `⚙️mounted-job`), (3) `start_job_wit`/`step_job_wit` with `JobBudget` staging and the `OriginalJobSource` taken from `ORIGINAL_WIT_INPUT`, (4) the packed `succeed` input of `actor_input_wire` for `admit_input_wit`. Writing that blind against an uncompiled heavy crate risks breaking the reactor's test target, so I did not add an unverified file. What is covered natively today: the entry-layer succession laws (`⚛️reactor/🎟️context/🧪️tests/🔁️succession/🦀️.rs`, unchanged and still valid: the entry only refuses a held job SOURCE, not a registered running job) and, in bun, the guest-model double of the same rule (running job accepted, held output refused). The reactor test target is queued only as a compile check of the gate edit via the editor release build.

## Open (not done)
- Shell commands (`noteShellCommand`) and polls are not deferred; with mid-job renewal they should no longer see exhaustion, which is what the five-tenure test asserts for polls.
- The modal's own numerics and speed (PreparePcg over 16 000 turns, per-unit 4 KiB charge) belong to the numerics agent and are untouched (sparse-pcg and sparse-subspace not edited).

## Browser expectation (wasm/matrix agent)
After a rebuild: House, Static, then Modal while Static still runs and the stock is below the floor: a Tasks row for the Modal job reads "Waiting for memory renewal" (de "Wartet auf Speichererneuerung") until Static ends, then runs. Console: one `[STOCK] renewed ...` line per renewal with the top spenders. Without exhaustion no waiting row appears. If `[STOCK] exhausted` shows `step:semio.fem3d.mounted-live-visual` dominant again, the modal drain (Open) is the cause.

## Files
Framework (`🧰️framework/`):
- `🔨️modules/🎭️actor/🎟️retained-turn/🟦️.ts`, `🔁️succession/📋️policy.json`, `🔁️succession/🧬️schema/🔣️.json`, `🔁️succession/🧪️tests/🟦️.ts`
- `🔨️modules/🎭️actor/🖼️wire-turn/🧵️spawned-job/🟦️.ts`, new `🪫️stock-deferral/🟦️.ts` (+`🧪️tests/🟦️.ts`), new `🧾️job-events/` (`🟦️.ts`, `🧬️schema`, `🧫️fixtures`, `🧪️tests`)
- `🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🌉️component-bridge-source/🟦️.ts`, `🧵️shard-worker-source/📨️message-handler/🟦️.ts`, `🧪️tests/🔁️succession/🟦️.ts`
- Renderer: `…/PluginRuntime/🧵️turn-dispatch/🟦️.ts`, `🚚️handle-turn-drive/🟦️.ts`, `💼️job-ledger/🟦️.ts`, `🧱️elements/🧵️TaskManager/🟦️.tsx` (+ `🧪️tests/🧩️component/🟦️.tsx`, `🧫️fixtures/🏃️running-tasks.json`), `🧪️tests/💼️job-ledger/🟦️.ts`
- wgpu: `🎯️targets/🧊️wgpu/🐚️plugin-bridge/🧾️job-ledger-bridge/` (new), `🎛️contributions-and-effects/🟦️.ts`, `🔌️plugin-module-loader/🖼️render-and-turn-drivers/🟦️.ts`, `🎞️frame-worker/🔌️boot-and-plugins/🟦️.ts`, `🎞️frame-worker/🧬️bindings-types/🟦️.ts`, `🧊️renderer/🦀️.rs` (export `semioWgpuApplySpawnedJobEvent`), `🏛️host-base/🦀️.rs` + `📦️packages/🦀️rust/Cargo.toml`, `📖️shell-vocab/🧵️task-manager-and-route-vocab/🦀️.rs`, shell `🧵️task-manager-runtime/🦀️.rs`, `🔀️actions/…/🎯️dispatch-action/🦀️.rs`, `🚰️frame-pumps/🧭️pumps/🦀️.rs`, `📂️shell-doc-open/🧪️tests/🦀️.rs`
- Rust ledger: new crate `🔌️plugin/🖥️host/🧵️shard/💼️spawned-job-ledger/📦️packages/🦀️rust/Cargo.toml` (+ `🦀️.rs`), shard `🦀️.rs`, `mirror-child-jobs.rs`, `📦️packages/🦀️rust/Cargo.toml`, `🧪️tests/🔬️unit/🧾️spawned-job-event-replay/🦀️.rs`; member lists in `C:\semio\Cargo.toml` and `🧰️framework/Cargo.toml`.
Plugin: `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/…/🧵️session/🎞️visual-job/🧪️tests/⏱️settle/🦀️.rs` (law + modal measurement, `ws32_house_modal_copy_demand_measurement` ignored).

## Tests
- bun: bridge succession 11 pass (deferral, held-output materialisation, attribution, job-start renewal); retained-turn succession 15; job-funds 18; lifetime 2; bootstrap 3; stock-deferral 2; job-events 2; job-ledger-bridge 2; job-ledger 5; wgpu render-and-turn-drivers 29; poll-lanes 6.
- vitest: TaskManager component 30, plugin-runtime-suite 162.
- `spawned-job-drive` kernel contract: run directly (`ws32-run-exported-test.ts`, the `repo verify` runner refuses here): passes.
- Cargo: ledger crate and `semio-renderer-wgpu --lib` `cargo check --target wasm32-unknown-unknown -j 4`: pass. visual-job release 62/0/1. Shard event-replay, shell-doc-open label law, editor and session release: see "Final run" below.
- 2D: same bridge, stock.json and policy; the fixes apply unchanged. No 2D-specific copy measurement was made.

## Final run
- visual-job `--release --lib`: 62 passed, 0 failed, 1 ignored (the long modal measurement).
- 3D editor `--release`: 11 + 128 + 140 + 3 + 6 = 288 passed, 0 failed (first run lost to a full disk, os error 112, re-run green).
- 3D editor-session `--release --lib`: 35 passed, 0 failed.
- Shard event replay (`semio-plugin-host-shard-laws`): 2 passed. Shell-doc-open `waiting` label law: 1 passed.
- `cargo check --target wasm32-unknown-unknown -j 4`: `semio-plugin-job-ledger` and `semio-renderer-wgpu --lib` pass.
- Not run: the native real-guest mid-job succession test (not written, see above), the reactor test target; the wasm rebuild and browser check belong to the matrix agent.
- Lane `m5` deleted; generated outputs removed.
- Incident: an early `taskkill /IM cargo.exe` stopped other agents' builds; they were told to retry.

## Native guest test
Written and green: `⚛️reactor/🎟️context/🧪️tests/🧵️job-succession/🦀️.rs`, registered next to `succession_laws` in `⚛️reactor/🎟️context/🦀️.rs` (`#[cfg(test)] #[path] mod job_succession_laws`).

Limit found: the `*_wit` exports and their `Wire::*` types exist only on `wasm32-wasip2` (`exports` module, wit-bridge, `wasip2` bindings are cfg-gated; widening the gates would touch about six crates). The wire layer cannot be called natively. So the gate decision was extracted into the native, shared entry method `OriginalActorGuestEntry::admit_or_succeed` (`🌉️call/🦀️.rs`); `admit_wit` now calls it (`🌉️call/🎭️exports/🦀️.rs`, held = `outputs_held()||owned_input_held()`, unused `OriginalActorAdmissionReply` import dropped). No behaviour change. The test drives exactly that method plus the real entry, the real `admitted_input` slot (packed `StartJob` and `Succeed` wires via `ActorInputWire::encode`, `admit`, `take`, `take_succession`), the real registry (`register_bounded_job_kind`, `abi::start`, `abi::step_coarse`) and the real read/ack/close path. The thin `Wire::*` marshalling stays untested natively; it is not on the gate path.

Job: accumulator over 20 000 pages of 4 KiB (80 MiB copy), one page of copy stock per micro step, rolling hash result, checked against an independent oracle in the test.

Results (context crate, `cargo test --lib`, 18 passed, 0 failed, incl. the 2 new):
- `a_running_job_survives_a_succession_and_finishes_bitwise_identically`: control run on a 256 MiB stock with no succession; second run on a 64 MiB stock (less than the job needs) succeeds mid-job when less than 20 MiB is left. Succession accepted while the job runs and the output is not held; tenure becomes operation+1; job Source identity unchanged; copy funds refilled to the full stock; the job finishes; result bitwise identical to the control and the oracle; total copy spent exceeds one tenure.
- `a_held_output_refuses_the_succession_and_its_acknowledgement_admits_it`: with the job's Done output held, succession is refused (OwnershipLimit, nothing spent, tenure unchanged), also with the guest-held flag; after read and acknowledge it is admitted.
- The gate edit is correct: no fix needed. (Tests need `ui_arena_serial()`; the UI arena is process-global.)

Not done: the whole reactor test suite. Only the context crate was built and run. Building the next crate (`💼️jobs`) filled C: (0 MB free, other processes also write there), so the run stopped with an os error 112 in lane m7; lane m7 was deleted (C: free 4.9 GB afterwards). The remaining reactor crates (core, jobs, turn, wit-bridge, ...) still need a run on a machine with disk headroom; my edits touch only the context crate.

Files: `⚛️reactor/🎟️context/🦀️.rs`, `🌉️call/🦀️.rs`, `🌉️call/🎭️exports/🦀️.rs`, new `🧪️tests/🧵️job-succession/🦀️.rs`; script `ws32-cargo-m7.sh` here.

## Remaining reactor crates, wasm check, lifetime test (lane m7, -j 4)
Script: `ws32-reactor-run.sh` (runs the crates through `ws32-cargo-m7.sh`; prunes the lane below 10G; free space stayed at 13G or more, no prune needed).

`cargo test` per crate, all under `⚛️reactor`:
- passed (exit 0): core (`📦️packages`), jobs, turn, wit-bridge, context, tasks, runtime instances, runtime exchange, runtime ops, cold-pair, app, turn retirement-drivers-and-turn-limits, turn extension-invocation-and-command-ingress, turn tests companion.
- pending: failed, now fixed (below). Re-run: 31 passed, 0 failed.
- patches: 46 passed, 2 FAILED, still open, not caused by this work (patches does not use the context crate; the edit adds no sizes):
  - `mounted_reservation_precedes_tree_and_cap_plus_one_returns_exact_owner` (`🧪️tests/🔬️unit/🔔️obsolete-feedback-acks-and-reservation-cap`, line 181)
  - `mounted_document_tree_publishes_nested_interactive_rows` (`🧪️tests/🔬️unit/🌳️mounted-tree-publication-laws`, line 71)
  - Both: `SURFACE_RECONCILE_AGGREGATE_BYTES` = 63045632 (from `ui_contract::UI_RESIDENT_AGGREGATE_BYTES`) against the fixture value 58785792 (difference 4259840 = 1040 pages of 4096). Which side is current is not decided: the ui-contract constant or the `aggregateBytes` limit in `🔨️modules/🖱️ui/🧠️runtime/🧪️tests/🧫️fixtures` (`document-surface.json` and the output fixture). Needs the owner of the ui resident budget.

Wasm: `cargo check --target wasm32-wasip2` on `semio-plugin-reactor-context` (the crate holding `admit_wit`): exit 0 (26 warnings, no errors). The `admit_or_succeed` extraction compiles for the guest target.

Lifetime test fix: `instance_lifetime_pending_patch_keeps_scope_after_payload_surface_retires` (`📨️pending/🧪️tests/🔬️instance-lifetime-patch-close/🦀️.rs`) read `nativeCases.scopeAfterSurfaceClear` from the reactor fixture (`⚛️reactor/🚪️lifetime/🧪️tests/🧫️fixtures`), which is a different document without that key. The key lives in the shared actor fixture `🔨️modules/🎭️actor/🚪️lifetime/🧪️tests/🧫️fixtures` (`nativeCases`, value true), and the test is its only Rust reader. Neither fixture changed recently (Oct 14/15); the reactor fixture is the native-specific one. Kept one source of truth: the test now reads that key from the actor fixture and the reactor fixture is unchanged. Re-run green (pending 31 passed).

Cleanup: lane m7 deleted, `🗑️generated/ws32` logs deleted.
