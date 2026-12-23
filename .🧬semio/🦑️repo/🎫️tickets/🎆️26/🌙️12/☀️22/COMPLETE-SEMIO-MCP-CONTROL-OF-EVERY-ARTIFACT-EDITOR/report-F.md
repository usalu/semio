# 📤️ Owner F: a one-block Note export spends its document-load budget

## Status
**Probable cause, fix in the shared tree, not yet measured.** Another worker (not F) wrote a fix, uncommitted, modified 2026-12-22 03:42: `RUNTIME_LIVE_CLEANUP_PUMP_CYCLE_EVENTS`, `runtime_live_cleanup_cycle_open`, `runtime_live_cleanup_pump_cycle` in `⚛️reactor/🏃️runtime/📦️instances/🔁️cleanup-turns/🦀️.rs`, and `moved` in `🧯️cleanup-pumps/🦀️.rs`. F measured the component published on 21 Dec, which lacks it. It stays probable until a rebuilt Note component has been measured with the probe. No test was run.

## Review of that fix (by reading)
It matches the trace: one caller event per turn and five per maintenance step give one progress turn in about five.

Under a document load one turn does run all five events: the first is unconditional, the next four need only a ready status, no cancellation, `!cx.should_yield()`, `items > 0` and `depth > 0`. The time slice does not gate them. A turn is 5 s with `2^30` work units, and the host driver policy grants 480 M operation items, so neither deadline, fuel nor items should end a cycle that costs about 11 M fuel.

What can still end a turn's cycle early:
- `cx.should_yield()`: turn deadline or fuel. `deadline_exceeded` also counts inside the retirement loan.
- `items == 0` or `depth == 0` after an event. Below `DOCUMENT_ARCHIVE_STEP_MINIMUM_ITEMS` (16) the cycle runs but the archive unit starves.
- A status other than `Ready`: a maintenance fault (zero progress, clock, resume, checkout), or `maintenance_pump.try_lock` failing.
- Five events spent without a finished step: a job poll that is not `Outcome`/`Terminal`, or `acknowledge_outcome` returning false, each uses one event; the step then spans two turns.
- A step that ends its session: close, drop and re-admission need more than five events, and `further` excludes `pump.terminal`, so such a step spans two turns.
- Further cycles only: the step moved no item, or the slice (`max(2 ms, remaining / 16)`, about 312 ms) is used up. One interpreted pass costs about 7 M fuel, so expect one to two passes per turn, which is about 80 to 160 turns for this load instead of about 900. `pump.moved` is reset at each call, so a cycle whose acknowledge happened in an earlier turn takes no further cycle.

The outer loop in `drive_turn_retirement` can call the cycle again while its own slice is open; it is not needed for one cycle. `elapsed` now times a whole cycle; an overrun is only traced, not a fault.

## Before measurement
`probe-export-f.py`: live gateway binary (cargo `dev` profile) and published `note` component (built 2026-12-21 21:48), private copy of `os-mcp`, artifact `ctl-note-1`.

- `artifact_export`: `BUDGET_EXCEEDED` after 163.45 s, `910 polls in 150 s, last status Running 10241/10244`.
- One host poll is one guest turn (`poll-input` / `turn-output`, status `MoreWork`), about 0.1 to 0.2 s.
- **Progress arrives in one turn of about five or six.** Of 958 consecutive poll pairs, 765 add 0 units; most of the rest add 49, 64 or 73.
- Guest fuel: about 4.0 M in a turn without progress, about 11 M in a turn with progress. Around polls 497 to 511: four turns `du=0, dfuel=4.0 M`, then `du=73, dfuel=10.8 to 11.7 M`, repeating.

```
499 dt 0.2 du 73 dfuel 10764004
500 dt 0.2 du 0  dfuel 4014385
501..503         du 0  dfuel about 4.0 M
504 dt 0.2 du 73 dfuel 11564760
```

## What this says
About 80 % of the round trips move nothing, each costing about 4 M guest fuel plus a 3.5 KB turn result on the host. The useful work of a ladder pass is small; 10 000 units are about 150 passes.

## Ruled out
- The 32-pump cap (`LIVE_CLEANUP_PRESSURE_STEPS_PER_TURN`): if it bound, every turn would hold several passes. F wrote a change lifting it, found this and reverted it.
- Sleeping between polls, unoptimised wasm (`opt-level = "s"`, thin LTO), per-turn fuel.

## Host side (secondary)
`sample` of the load thread at about 100 s: about 63 % in `KernelPollOutput::advance` (receiving the turn result), about 27 % in the guest interpreter, `_platform_memmove` 26 % self. Hot crates still at `opt-level = 0` in the `dev` profile: `semio-framework-value-native-receiver-protocol`, `-schema-engine`, `-schema`, `-intrinsic`, `-native-storage`, `-native-cursor-backing` (about 15 % of attributed self samples). Not changed, not measured.

## Tests (not run)
- The other worker's gate test `pump_cycle_laws` read `pump-cycle-cases.json`, which did not exist at 04:00, so the crate's tests could not compile. F added that file to match the test; the test code is unchanged. If the author adds their own version, theirs wins.
- F added `pump_cycle_load_laws` with `pump-cycle-load-cases.json`: turn upper bounds of a 10 244-unit load over the gate (161, 81, 6, 1281 turns; one event per turn would need about five times as many). The numbers were computed by an independent Python model. It models the gate, not `drive_turn_retirement` or the job session.
- Command (not run, F starts no build): `repo cargo --store=shared --configuration=prototype -- test -p semio-plugin-runtime-instances --lib pump_cycle`

## After measurement (not done)
1. `repo run @semio-tech/s-dev-composition:generate:prototype --output=stream`, then reconnect the `semio` MCP server.
2. `ps -axo pid=,command= | grep "[s]emio-os-mcp stdio"` gives `<pid>` and `<binary>`.
3. `python3 "<ticket>/probe-export-f.py" <binary> <pid> ctl-note-1` prints `seconds`, the reply and `loadPolls`; trace in `🗑️generated/F/trace.txt`. It copies the workspace itself and leaves `os-mcp` untouched.

Before: 163.45 s, `BUDGET_EXCEEDED`, `loadPolls` 959, one progress turn in five or six. Confirmed if almost every load poll adds units and the export succeeds. If progress still arrives every fifth turn, the cause is one of the early ends above or in `drive_turn_retirement`.

## Files
- F added: `probe-export-f.py`, `report-F.md`, `🗑️generated/F/{before.txt,trace.txt}` (ticket folder); `pump-cycle-cases.json`, `pump-cycle-load-cases.json` and the `pump_cycle_load_laws` module in `⚛️reactor/🏃️runtime/📦️instances/🔁️cleanup-turns/`.
- F changed no product behaviour.
- One `blocker_report` (g1-m14-385).

## Follow-up: unfinished functions from commit a4148354808d
Meaning was derived from the callers, tests and the TypeScript oracle.

- `semio_plugin_job::preview_resume_after_ack(acknowledged, funded, yielding, cancelled)`: true only for acknowledged, funded, not yielding, not cancelled. `drive_agent_lane_preview` uses it, so a funded acknowledgement resumes the producer in the same turn; any other acknowledged case resumes on the next turn.
- `PendingLatestWinsCommand::request_composed_result`: records that the host will read this operation's composed result. Nothing read `retain_composed_result` before. Now the private child-group publication waits for outbox room only when the result was requested (`ComposedGestureResult::publication_ready`) and queues only then; the one-shot mount carries the flag. Before, every composite gesture queued a result that no production host takes (only the testing laws and the close ladder drain the 64-slot outbox), so the publication would wait after 64.
- `ComposedGestureResult::take_for_operation`: specified by the orphan test `receipt-selection.rs`, now included as a module. No production caller yet.
- Also missing: `test_retained_ephemeral_after_document_edit` (new law: a presence completion after a document edit faults `interactive-job.stale` and publishes no presence), `ToolOwnerWitness::owner_type_name()` and `test_with_name` (the field is now private).
- Stale test code: `NativeClose` lacked `prepared_operation_envelope_actor`; `🛂️manifest/🌲️canonical/🧪️tests` used removed APIs and was ported (two dev-dependencies added to the contribution crate). Another worker was editing that crate at the same time.

### Verification (2026-12-22, about 11:35)
| What | Result |
| --- | --- |
| `check --tests` (before the later fixes) | `semio-plugin-tests-12`, `-05-4`, `runtime-instances`, `decl-registry`, `semio-os-channel(-tests)` compiled; `tests-12-2`, `composition-publication` and `manifest-contribution` did not (fixed afterwards) |
| `semio-plugin-tests-05-4` | exit 0, the target holds 0 tests |
| `tests-12 agent_lane` | not run: `tests-01` failed on a `==` in the new ephemeral law; fixed to `std::ptr::eq`, not recompiled |
| `runtime-instances --lib pump_cycle`, `decl-registry --lib snapshot_service` | not run: build stopped by low disk, then a missing dependency in `semio-os-store-codec-factory` (another worker added it during the build) |
| Combined run `t20` | no test results: first `semio-renderer-wgpu-program-bridge` (missing dependency), then `semio-os-run`; no `t20.txt` and no `t20` process left |

**Open, outside F's part:** `🏃️run/🧠️wasmtime-node-host/🦀️.rs:894` does not cover the new `AppCommand::{BeginProjectionCapture, PollProjectionCapture, ReadProjectionCapturePage, …}` variants (channel work), so `semio-os-run` does not compile.

Never compiled since their last edit: the `tests-01` law and host function, `ToolOwnerWitness`, the `NativeClose` stub, the ported canonical test.

## 🪜️ 3D live adaptive: lines taken out until the author's mounted half arrives

`adaptive-pass`, `adaptive-stages` and `🧪️tests/🪜️adaptive` stay on disk untouched and unmounted. Live 3D refuses `mesh.adaptive` (`fem3d.numerical-controls-unsupported`, label `live_unsupported`, EN/DE); the full analysis keeps adaptive. A newer version from the author wins. To re-add, restore the "removed" text of each entry.

### `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧵️session/🎞️visual-job/🦀️.rs` line 103

Removed:
```rust
#[path = "🔁️adaptive-pass/🦀️.rs"]
mod adaptive_pass;
pub use self::adaptive_pass::*;
```

### `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧵️session/🦀️.rs` line 99

Removed:
```rust
use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::Fem3dAdaptivePasses;
```

### `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧵️session/🦀️.rs` line 134

Removed:
```rust
record_terminal, request_ui_refresh, RequestKey
```
Now:
```rust
record_terminal, RequestKey
```

### `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧵️session/🚀️session-api/🦀️.rs` line 408

Removed:
```rust
/// 🪜️ The error history of the adaptive loop for the readout: the mounted session's own passes while it runs (or after it ended), else the report of the cold loop of this document; `None` when `mesh.adaptive` is off or nothing has run.
pub fn adaptive_history_view(render: Option<AppRenderOperationContext>, doc: &Fem3dSnapshot) -> Option<semio_s_fem_app_surface::AdaptiveHistoryView> {
    let mounted = render.and_then(|render| {
        let shell = MOUNTED.with(|registry| {
            let registry = registry.borrow();
            let current = registry.current.iter().flatten().find(|current| current.matches(render))?;
            Some(registry.shells[current.shell as usize].clone())
        })?;
        let owner = shell.try_borrow().ok()?;
        let status = &owner.as_ref()?.passes.status;
        (status.enabled && !status.history.is_empty()).then(|| semio_s_fem_app_surface::AdaptiveHistoryView::new(&status.history, status.target_percent, status.iteration_limit, status.stop))
    });
    mounted.or_else(|| {
        let report = semio_s_artifact_fem_3d_engine::fem3d_engine::fem3d_adaptive_report(doc)?;
        let limit = doc.mesh.as_ref().map_or(0, |mesh| mesh.adaptive.max_iterations as usize);
        Some(semio_s_fem_app_surface::AdaptiveHistoryView::new(&report.history, report.target_percent, limit, Some(report.stop)))
    })
}
```
Now:
```rust
/// 🪜️ The error history of the adaptive loop of the cold analysis of this document; `None` when `mesh.adaptive` is off or nothing has run. The live session refuses adaptive documents.
pub fn adaptive_history_view(doc: &Fem3dSnapshot) -> Option<semio_s_fem_app_surface::AdaptiveHistoryView> {
    let report = semio_s_artifact_fem_3d_engine::fem3d_engine::fem3d_adaptive_report(doc)?;
    let limit = doc.mesh.as_ref().map_or(0, |mesh| mesh.adaptive.max_iterations as usize);
    Some(semio_s_fem_app_surface::AdaptiveHistoryView::new(&report.history, report.target_percent, limit, Some(report.stop)))
}
```

### `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🖥️play-app/🦀️.rs` line 851

Removed:
```rust
adaptive_history_view(render, doc.snapshot)
```
Now:
```rust
adaptive_history_view(doc.snapshot)
```

## 3D visual job: state of the frozen-copy overlay (no overlay entries added)

There is no consistent version from before the rewrite to put into `overlay-by-hand`:

- `f7277870b18d`, `HEAD` and every version in the replica store (journals and newest snapshot; 23 of 2242 fem/scene blobs are missing) already use the missing types. `🎞️visual-job/🦀️.rs` and `🧵️session/🦀️.rs` exist in one published version each.
- Never defined anywhere (not in `f7277870b18d`, no commit touching fem or ui scene adds them, no store version, `.cache/f/lost`, `.cache/f/conflicts` or frozen copy): `MeshBuild`, `MeshBuildStage`, `MeshBoundaryStorageQuote`, `StaticSolution`, `StaticVisualScalar`, `Fem3dFaceAnchorCursor`. So there is no definition file to restore from.
- Defined but not reachable: `World3dSnapshotStore` is private in `🧰️framework/🔨️modules/🖱️ui/🎬️scene/🌍️world3d-snapshot/🦀️.rs` (mounted by `🎬️scenes/🌍️world3d/🦀️.rs`, not re-exported); `World3dPagedMeshWriter` is in `…/🎬️scene/📐️mesh-record-order/`, which nothing mounts; `DirectSolveJob` is in `✏️s/🔨️modules/🏗️fem/⚙️engine/🔢️sparse/🎵️subspace/🎯️direct-static/`, which nothing mounts (and it imports the undefined `StaticSolution`).

## 3D editor in the frozen copy: hand overlay (supersedes "no overlay entries added")

The version before the rewrite (commit `95907161be5b`) is in `overlay-by-hand/`. The live tree keeps the author's version.

- From `95907161be5b`: `🧵️session/🦀️.rs`, `🎞️visual-job/🦀️.rs`, `📸️snapshot-preflight/🦀️.rs`, `📄️page-job/🦀️.rs` (plus our face-load arrows and support glyph positions through `fem3d_solid_face_point`).
- Live with the rewrite taken out: `🚀️session-api/🦀️.rs` (no surface frames, `ToolRun` consumer or superseded-result handling; static values from `pcg`), session `Cargo.toml` (engine dependency), `🖥️play-app/🦀️.rs` (no analysis ToolRun observer, no `geometry:in`, no `linked_window_transient`), `🔌️json-io-and-arg-helpers/🦀️.rs` (no `geometry:in` port), 2D `🎛️play-app-editor/🦀️.rs` (no ToolRun observer, no `linked_window_transient`).
- Unmounted by these versions: `surface-*.rs`, `symbol-copy.rs`, `📌️surface-pin`, `📥️geometry-import`.
- Missing in the frozen build: 3D surface export frames, the analysis ToolRun entry (2D and 3D), 3D geometry import, the mesh panel's per-solid quality report (empty list). 3D live adaptive stays refused.
- Not verified by Cargo: static name, call and trait checks and a parse of each file only.
