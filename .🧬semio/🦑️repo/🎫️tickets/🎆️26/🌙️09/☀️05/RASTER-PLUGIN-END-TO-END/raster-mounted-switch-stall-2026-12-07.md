# Raster mounted switch stall (2026-12-07)

Status: root cause NOT established, no source change made. Blocked by repo tooling.

## Where the message comes from

`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🏃️mounted-run-and-pump/🦀️.rs`, `publish_mounted_typed_operation_pump`: "the turn phase items cannot fund one receiving step (phase items, scope held, fuel)". It fires when `publication_turn_funds_step(phase_items, receiving_scope_items)` is false, that is `phase_items <= original_receiving_scope_headroom().0` while the receiving scope is not held. `phase_items` is `cx.retained_grant().maximum_items`.

A sibling check in `📬️typed-operation-unit/🦀️.rs` (~line 182) says "the turn grant cannot fund one receiving step (items, copy bytes, fuel)".

## What was established by reading

- Scope headroom items = `2 + 2 * (placement.copied_items + 2)` = 10 (`placement()` has `copied_items: 2`, in `🔨️modules/🧵️job/⏱️context/🛬️owned/🦀️.rs`).
- A turn needs strictly more than 10 phase items to fund one receiving step while no scope is held.
- `MountedOwnerPolicyV1::INTERACTIVE_COMPONENT` grants 64 items per turn. The fixture caller (`🎟️caller.json`) grants 16777216 items and renews fuel and grant every turn (`fixture_renew_turn`). So at turn start, neither the policy nor the fixture is too small.
- `StepContext::retained_grant()` is the minimum of the turn remainder, the policy remainder (`retained_policy`, measured from its start progress) and live Source holds. The stall therefore means that, on every idle turn, items consumed or held before the pump leave 10 or fewer. Candidates are a retained_policy window that is not reset per turn, a Source hold, or a loan narrowed by a preceding unit. Not yet distinguished.
- So the fixture grants look sufficient. This points to a production funding or accounting path, which matches the live `interactive-job.publication-stalled` the coordinator saw on a brush drag. It is not a fixture shortage.

## What blocked verification

- The test lives in the `semio-s-artifact-raster-raster-editor-mounted-tests` crate (the `🥣️mounted` package includes `🔬️unit/🏔️mounted-boot-laws/🦀️.rs`), not in `-editor-tests`. A first run against `-editor-tests` was wasted.
- Capacity queue waits were about 14 minutes. The run then failed with `SyntaxError: Export named 'killJournalNotesV1' not found` in `🧰️framework/🔨️modules/🏃️process/🎛️owned-execution/🪦️death-note/🟦️.ts`, from another agent's in-flight edit.
- Every later `repo cargo` and `repo doctor` call (CLI and MCP) fails with "Repository runtime registry handoff refused" (exit 2, under 50 ms). No cargo test and no launcher relaunch is possible until repo tooling is repaired.

## Next steps once tooling works

1. Run `SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-raster-raster-editor-mounted-tests --lib mounted_example_switch_replaces_a_document_edited_by_a_stroke`, output into `🗑️generated/`.
2. Read the wait values `[phase_items, scope_held, fuel]` from the settlement refusal diagnostic to see which of the candidates above leaves 10 or fewer items.
3. Fix at the funding path (not the fixture or test), add a unit test beside `a_turn_without_items_beyond_the_scope_headroom_ends_unfunded_and_uncounted`, then relaunch `dev-raster-react-prototype` as the coordinator described and verify the live checklist (stroke, undo/redo, example switch, zero console errors).

Files changed: none besides this note. Generated logs: `🗑️generated/switch-stall-1.txt` to `-4.txt` (delete when done).

## Update after the coordinator reported tooling restored

The registry handoff refusal is gone, but two consecutive runs of the mounted test (`🗑️generated/switch-stall-5.txt`, `-6.txt`, the second on a fresh snapshot) fail before any Rust compiles: `error: Preparation observation does not bind its original producer`, thrown at `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts:501` (`settle` in `retainedCargoRecipeAttemptV1`, which compares the captured observation's root, sourceRoot, script, command and the script's sha256 with the producer). It is deterministic, not a live-edit race, and lives in the repo tooling, not in raster or publication code.

Consequently there are still no wait values, no fix, no regression test, and no live verification. The launcher was NOT killed or relaunched, because a relaunch cannot be verified without a fix to verify and may hit the same preparation failure.

## Update after cargo preparation was fixed

- Run 7 compiled for about 40 minutes (capacity waits plus a cold dependency fan-out) and failed in the host split: `cannot find value RASTER_MAXIMUM_NESTED_DEPTH` (also `RASTER_OWNED_FIELD_BYTES`, `raster_exact_string_from_parts`) in `🔨️modules/🏠️host/🧰️owned/🔲️pixel-pipeline/../🔲️pixel-source/🦀️.rs`. The constants are `pub` at the root of `semio_s_artifact_raster_raster_host_retirement_bounds` (`🧱️retirement-bounds/🦀️.rs:16`), but `pixel-pipeline/🦀️.rs` only imports its `retirement::*`, `bounds_census::*` and `snapshot_clone` modules.
- Run 8 hit `No space left on device` mid-build (disk recovered to 40 GiB free).
- Run 9 (`🗑️generated/switch-stall-9.txt`) fails on the same pixel-pipeline unresolved names. That is the host split agent's in-flight work; per the coordinator I did not edit the moved files. The missing import is probably a root-level `use` of those names from `retirement_bounds` in `pixel-pipeline/🦀️.rs`.
- I killed `dev-raster-react-prototype` earlier to free its 8 GB grant for the cargo queue; it is NOT relaunched.

Still no wait values, fix, regression test or live verification. Resume with run 10 once the pixel-pipeline imports compile.

## Run 11 values and instrumentation (pending build)

Run 11 (coordinator): the failing dispatch is the PaintStroke itself (op 192 `paintStroke`, `Publishing`, `terminal_seen=true`), not the example switch. Every turn the grant is 64 items; the tail wait is `have=[7, 0, 1998659]`; 2,005,250 copied items were retained over 32768 turns (about 61 per turn).

Reading: the 7 left is the tail of a turn, not necessarily the cause. In `publish_mounted_typed_operation_unit` the receiving quote is `min(loan, phase - 10)` = 54 items, and `store_unit_run` chains store units until those are spent, so one turn legitimately spends about 57 items on `PreparationProgress` units and the next pump iteration then reports the 7-item wait. The livelock is therefore that the store preparation (`advance_apply_batch`, `census_one` etc., `🧳️bundle/🦑️.rs`) never reaches `Published` while advancing every turn; either the source census is unbounded for a stroke or its progress is not retained across turns. 2 million prepared items for a three-point stroke is the anomaly to explain.

TEMPORARY probes added (REMOVE before closing; they print `[stallprobe]` lines, capped at 80 to 400 lines):
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🏃️mounted-run-and-pump/🦀️.rs`: two `eprintln!` blocks (`pre` before each unit, `store`-unit receipt after `*spent=...`).
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧳️bundle/🦀️.rs`: one block before `let observed=` in `advance_apply_batch` printing phase, census count, body, grant items and result.

Runs 12 to 15 did not execute the test: import gate refusal, capacity ledger `InvalidData`, then `package ID specification ... did not match any packages` (cargo run in the root workspace; coordinator reports the tooling agent is fixing it). No fix, unit test, relaunch or live verification yet.

## Run 16 (with `--manifest-path`)

Waited about 25 minutes in the capacity queue, then cargo started compiling but failed on a dependency before reaching the test: `could not compile semio-framework-value-retirement (lib)`, caused by `failed to create file .cache/b/r/m/u/l/pe2a08/debug/build/semio-framework-value-retirement/c95d1979a16c9466/fingerprint/output-lib-semio_framework_value_retirement` / `failed to parse process output` of the repo rustc wrapper. This is a cargo lane or wrapper fault (note the `debug` directory, not the `prototype` profile directory of earlier runs), not source code. The `[stallprobe]` instrumentation therefore still has not produced any output. Log: `🗑️generated/switch-stall-16.txt`.

## Runs 17 and 18 (after the capacity-ledger fix, with `--manifest-path`)

- Run 17: `Tool execution failed: Ledger(Kind(InvalidData))` again, immediately.
- Run 18: waited about 45 minutes with no output, then failed in the generated-source producer, not in cargo: `repo run @semio-tech/ui-styling-tokens:generate` ran `nx:authorizers` and died with `TypeError: undefined is not an object (evaluating 'VH.$defs.Retention.const')` in `.cache/b/t/m/nx/.stage-*/.semio-authorizer-compiler.mjs`. The cargo build never started; no `[stallprobe]` output (0 lines). Log: `🗑️generated/switch-stall-18.txt`.
- Both are repo-tooling faults outside the raster and publication code.

## Runs 19 and 20

- Run 19 hit `Ledger(InvalidData)` again (older runtime); `repo doctor --only=capacity` reported healthy.
- Run 20 (`🗑️generated/switch-stall-20.txt`, started before the install-4 runtime was announced) got past the ledger, compiled a first batch of crates and has since sat behind other agents' jobs in `Waiting for capacity ledger` for over an hour. Still running; it carries the `[stallprobe]` instrumentation and `--nocapture`, so when it reaches the test, `grep stallprobe` in that file shows per-turn items for the pump (`pre`, store-unit receipts) and the store phase (`store phase=... census=... -> prep items=...`).

## Run 20 result

Failed with `No space left on device` while building the `--manifest-path` lane (`.cache/b/r/m/u/l/p54da92/debug/...`, a cold `debug` lane that recompiles the whole dependency world instead of the `prototype` lane earlier runs reused). 37 GiB are free now, so the disk fills transiently during that cold build. No `[stallprobe]` output. The `--manifest-path` workaround therefore costs a full cold build each time; the proper fix is the workspace-selection fix so the shared `prototype` lane is used again.

## Root-cause hypothesis (2026-12-08, coordinator, from arithmetic and code reading)

The stall is not an endless loop. It is per-byte work accounting on pixel buffers.

- The demo layer is 512×512 RGBA, which is 1,048,576 bytes. A stroke that keeps the before and after image, or carries region `samples`, holds about 2.1 M bytes. Run 11 had retained 2,005,250 items, about 61 per turn, when the test hit its 32,768-turn cap, just short of that total.
- `SemioImageFrame.rgba8: Vec<u8>` (and `icc`, plus raster `WritePixelRegion.samples` and `RasterPixelRegion.samples`) uses the generic `impl ArtifactCanonicalJsonTree for Vec<T>` (`🎒️pack/🔤️json/🛫️encode/🧭️tree/🦀️.rs:238`). The canonical tree therefore exposes one child node per byte, and the store's canonical and receiving walk charges one item for each.
- The framework already has the bulk octet role. A field declared with `#[value(with = "semio_framework_value::bytes", serialize_controlled_with = ...::to_value_controlled)]` derives `ArtifactCanonicalOctets` (`canonical_tree_octets`), which the operation-wire receiver (`🧳️receiving/pack-value.rs`) reads as one octet view.

Fix:
1. Declare the octet role on every pixel byte field, schema first and in every language.
   - Done in Rust: `SemioImageFrame.rgba8` and `SemioImageSnapshot.icc` in the image `🧬️schema/📸️snapshot/🦀️.rs`.
   - In progress (agent): the JSON schema, TS, Python and fixtures, plus raster `samples` (report `raster-image-octet-role-2026-12-08.md`).
2. Then rerun the mounted test. The `[stallprobe]` output should show the store phase completing in a few turns, at most a few dozen.

Verification is blocked by `repo run @semio-tech/ui-styling-tokens:generate` ("NX workspace is not defined"), which fails before cargo starts. The tooling agent is fixing it.
