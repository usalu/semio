# Live result previews and existing openings: design (core-rust, 2026-12-22)

Design only. No code written, nothing compiled or run. `file:line` was read on 2026-12-22 and may drift.

Paths: `F` = `🧰️framework`, `P` = `F/🛍️products/💻️os/🔨️modules/🔌️plugin`, `B` = the CAD `✳️any` subset, `C` = `B/✏️editor`, `E` = `C/⚙️engine/🕹️interaction`, `K` = `F/🔨️modules/🧊️3d/📐️brep/⚙️engine`, `I` = `📐️cad/🎬️interaction-spec`.

## 1. Where the preview runs

### What exists

| Mechanism | Where | Fit |
|---|---|---|
| Multi-step retained work returning `Progress` | `P/🧵️retained-command/🔖️checkpoint-and-work-contract/🦀️.rs:84` | rejected by the trace below: delays pointer moves |
| CAD's own retained work | `C/🧵️retained-command-tools/🦀️.rs:231`, contract `:160` (7.5 ms step budget) | every command finishes in one step today; the preview needs its own work type |
| Progress and Cancel above the pane | `C/⏳️operation-progress/🦀️.rs:14` | not usable: it follows one long operation, the chosen design has many short ones |
| Self re-dispatch | `Effect::DispatchAction`, `F/🔨️modules/🎠️kernel/🦀️.rs:321`; used by flow's eval tick | chosen: one short command per slice of kernel work |
| Resumable boolean | `K/🔀️boolean-transform-and-copy/🦀️.rs:37,50` (takes `StepContext`) | union, difference, intersection |
| Resumable other operations | `K/⏱️operation-jobs/🦀️.rs:456,494`, `cancel` `:104` | extrude (`ExtrudeWireJob`), split |
| Supersede epoch | `F/🔨️modules/🧵️job/🔀️supersede/🦀️.rs:14` | cancels on document replacement |
| Scene-revision cache | `E/🔎️index/🦀️.rs:513`, revision from `P/📜️declaration/🪆️child/🦀️.rs:640` | pattern for the result cache |
| `ToolRun` | `F/🔨️modules/⏯️tool-run` | rejected: a user-started run with its own panel, start and finalize |

### Spike: can a running job delay a pointer move? Yes

Paths below are under `P/🧵️instance` unless they start with `P`. Read only, not measured.

1. `worldPointerMove` is an **ordinary** typed operation: it is ordinary when its factory names no latest-wins target (`P/🎮️command/📥️admission/🦀️.rs:305`, `📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs:57,213`). The default is none (`P/📜️declaration/👷️job/🧾️bounded-proof-and-factory-registry/🦀️.rs:64`) and CAD does not override it.
2. Pending commands wait in one FIFO per instance; only its front is advanced (`🧾️typed-operations/📥️staging/📬️publication/🖱️inline-interaction-and-latest-wins/🦀️.rs:68`).
3. An ordinary command does not start while another ordinary one is in `Worker` or `Publishing` (same file `:47` and the `pending.ordinary() && ordinary_typed_operation_unsettled()` gate in `advance_latest_wins_command_one`). The gate is per instance, across all windows.

So a multi-step `previewResult` declared like every CAD command blocks **every** later pointer move for its **whole** duration. The first variant is out.

A multi-step job with a latest-wins target would pass the gate, but still costs too much:

- With any tool operation mounted, a turn does one publication unit (`🧾️typed-operations/📥️staging/📬️publication/🔁️stall-witness-and-unit-advance/🦀️.rs:56`), rotating between the mounted operations (`:90-120`) and alternating with pending admission.
- A worker unit re-runs the job's step up to 256 times until a 4 ms wall (`👷️jobs/📥️staging/🧾️typed-operations/🦀️.rs:56`, `P/👷️job/🦀️.rs:257,260`). The job cannot hand the turn back early: its step fuel is a loan (`P/🧵️retained-command/🔄️full-operation/🦀️.rs:653`).
- A pointer move needs several units, each followed by up to 4 ms of preview work.

**Therefore the second variant applies: one short command per slice, re-dispatched with `DispatchAction`.** No lock is involved: the guest runs one unit at a time.

### Design

- **Key** = hash of (snapshot id, pane model child revision, interaction id, commit action, canonical JSON of the resolved commit params). The params are the commit's own expressions on the live context, so preview and commit cannot differ.
- **Slot**: process-wide, per (app instance, window): `wanted {key, action, params, pane}`, the running kernel job with its operands, the last ready result, the armed flag, progress. The kernel job lives here, not in the command.
- **Pointer move** (and every other input command): evaluates params; if the key differs from the session's `resultKey`, writes `wanted` to the slot, stores `resultKey` and emits `DispatchAction { action: "previewResult", args: { windowId }, delay_ms: 0 }`. No kernel call, no scene walk: O(params).
- **`previewResult`**: an ordinary CAD retained tool with one step, **declared latest-wins** on `windowId`, so moves never wait for it and duplicate hops collapse. It checks the scene revision against `wanted`, advances the job for at most one slice (`SLICE_US = 2000`, measured later), and either re-dispatches itself or stores the result. It emits no mutation and no window transient (a concurrent move would supersede a transient write); it sets `ui_scope` so the window re-renders and reads the slot.
- **Delay bound**: a pointer move waits at most for one slice already running plus that hop's short publication, not for the job. One kernel unit longer than the slice cannot be interrupted.
- **Throughput** is the price: one host round trip per slice. Not measured.
- **Cancel**: `x`, Escape and tool change drop the slot's job. A new key from a selection or scene change drops it at once; a changed number only lets it finish, then starts `wanted`, so dragging does not starve it.
- **Progress**: a CAD status row "Computing… n %" / "Wird berechnet… n %" from the slot, with a cancel control.
- **Last valid result** stays drawn as stale (tone `warning`) while the next one computes.
- **One-step kernel calls.** Curve edits, explode and sheet extrusion have no resumable form. Measure each on 1,000-segment input; anything above the slice needs a staged kernel form (kernel-commits).

## 2. Contract text

Proposed addition to `interaction-richness-contract.md`:

> ### Result previews
> - Display item `{"kind":"result","id","role"}`: the result of this tool's commit for the current context. It has no parameters. It draws the created curves, face outlines and solid edges; consumed objects are drawn dimmed. While computing it draws the last result of this session as stale; refused or never computed, it draws nothing.
> - Path root `result`: `status` (`"computing"`, `"ready"`, `"refused"`), `reason` (localized text), and the measures of section 3. A missing measure is null, so its row hides.
> - `commit.operation` names one action below. `command.finish` is removed for these tools.
> - Commit with a matching key and status `ready` applies the cached outcome. While computing, commit arms the slot: the last hop dispatches the commit again, which then applies the cached outcome; cancel disarms. With status `refused`, commit is rejected with the same reason and the session stays open.
> - A key whose scene revision is no longer current is never applied; it is recomputed.
> - Every commit is one transform-tool transaction, so one undo step, including all consumed and created objects.

| Tool | Action | Parameters | Refusals (existing codes unless marked new) |
|---|---|---|---|
| solid.booleanUnion | `solid.union` | `targets` | `union-needs-two`, `not-solid`, `no-kernel-solid`, `kernel`, `empty-shape` |
| solid.booleanIntersection | `solid.intersection` | `first`, `second` | `select-solid-operand`, `not-solid`, `kernel`, `empty-shape` |
| solid.booleanDifference | `solid.difference` | `base`, `cutters` | `select-solid-operand`, `not-solid`, `kernel`, `empty-shape` |
| edit.fillet | `curve.fillet` | `first`, `second`, `radius` (> 0) | `two-different-curves`, `curves-parallel`, `curves-not-coplanar`, `corner-needs-straight-ends`, `corner-unreached`, `corner-on-end`, `corner-too-large`, `positive-distance` |
| edit.chamfer | `curve.chamfer` | `first`, `second`, `distance` (> 0) | as fillet |
| edit.trim | `edit.trim` | `targets`, `cutters` | `select-to-cut`, `select-cutter`, `not-a-cutter`, `vertical-cutter`, `cutters-miss` |
| edit.split | `edit.split` | `targets`, `cutters` | as trim |
| edit.join | `curve.join` | `targets` | `join-needs-two`, `no-shared-end` |
| edit.explode | `edit.explode` | `targets` | `select-to-explode`, `explode-needs-planar-faces` |
| surface.extrudeCrv | `surface.extrude` | `curves`, `distance` (> 0), `direction` (unit vector, default +Z), `bothSides` (bool, new) | `select-curve`, `positive-distance`, `invalid-direction`, `invalid-flag` |

- Rules of the parameter table apply: exact names, no fallback to context fields, unknown name is an error.
- `positive-distance` reads "enter a positive distance" / "gib einen positiven Abstand ein"; all codes above already have EN and DE text in `E/🚫️refusal`. No new commit refusal is needed for these tools.
- Keys are unchanged: `f` / Enter commits, `u` steps back, `x` cancels and cancels the job.
- Trim keeps today's side rule (curves drop the piece holding the start; solids keep the side of the object origin). Choosing the side by a click is a separate change: add `drop` (point) then.
- extrudeCrv consumes nothing, as today.

## 3. Rows from the result

| Tools | `result` members |
|---|---|
| union | `volume`, `overlapVolume` (sum of operands − result), `parts` |
| intersection | `volume`, `parts` |
| difference | `volume`, `removedVolume` (base − result), `parts` |
| split | `parts`, `volume` (sum, solids), `length` (sum, curves) |
| trim | `parts`, `removedVolume`, `removedLength` |
| fillet, chamfer | `length` of the joined curve, `cornerLength` (arc or bevel), `tangentLength` |
| join | `parts` (curves after), `length`, `closed` |
| explode | `parts` |
| extrudeCrv | `area` (planar sheets only), `parts` |

- Values come from the kernel's exact measures on the result shapes; operand volumes from the same per-object cache as selection records (`SceneIndex::measured`). Mesh-only or non-exact → member null.
- Each tool gets a readout with these rows (EN and DE labels) and, when refused, one row showing `result.reason` with tone `error`.
- Spec changes: `ExprPathRoot::Result`; `DisplayItemSpec::Result`.

## 4. Fixtures and oracle

New folder `I/🧪️tests/🧫️fixtures/🔮️results/` (`🔣️.json`, `🐍️oracle.py`). Each case: scene, action, params; expect refusal code, or measures, part count and bounding box. Third-party oracle: OpenCASCADE through `cadquery-ocp` (booleans, fillet/chamfer of wires, splitter, prism, `GProp` measures), provisioned through the repo's Python dependency setup, never a runtime dependency. The oracle must also assert the closed forms listed here.

| Tool | Cases | Closed-form check |
|---|---|---|
| union | two overlapping boxes; touching; disjoint; one operand | 2+2 m boxes, 1 m overlap: V = sum − overlap |
| intersection | overlapping; disjoint (`empty-shape`); box and cylinder | overlap box volume; quarter cylinder πr²h/4 |
| difference | notch; through hole; cutter swallows base (`empty-shape`); split into two | V = base − overlap; hole: V − πr²h |
| fillet | right angle; 60°; radius too large; parallel; arc end | tangent t = r / tan(α/2); arc r(π − α) |
| chamfer | right angle; unequal legs; too large | bevel 2t sin(α/2) |
| trim | line by plane; box by plane; cutter misses | remaining length, V/2 |
| split | polyline by two planes; box at middle; curve cutter | parts, sums equal the input |
| join | two, three, closing a loop, gap above 1e-6 | total length, `closed` |
| explode | box; triangle polyline; cylinder (`explode-needs-planar-faces`) | 6 sheets, 3 lines, areas |
| extrudeCrv | line; closed square; circle; both sides; distance 0 | area = length × distance |

Session fixtures (Rust and TypeScript): key stable under unrelated moves; key changes with radius and scene revision; commit on a matching key equals the preview; commit while computing publishes once; cancel publishes nothing; one undo restores the scene. Rust speed test: pointer move during a 1,000-face boolean stays under 1 ms p95 and calls no kernel.

The TypeScript simulator has no exact kernel: it shows `result.status` and the oracle's recorded measures from the fixture, and says so in its output. It does not imitate booleans.

## 5. File ownership

| Owner | Files | Work |
|---|---|---|
| core-rust | `I/🦀️.rs`, `I/🧮️evaluate`, `E/🦀️.rs`, `E/🖼️display`, new `E/🔮️result` (key, slot, cache, record, one-slice driver), `E/🔎️index` | `result` item and root, key on moves, commit reuse, openings in `scene.host` |
| kernel-commits | `E/🔀️solids`, `E/〰️curves`, `E/🌀️surfaces`, `E/🏗️construct`, `E/📏️measures`, `E/🚫️refusal`, `E/🧪️tests/🧾️commits` | each action as `plan(request) -> ResultJob` with `step(cx)` (`Send`, held in the slot), using the resumable kernel jobs; result measures; openings record on `construct.hosted` |
| shape-edit | the ten interaction JSON assets | actions, params, `result` item, readout rows, EN/DE |
| oracle | `I/🧬️schema`, `🔮️results` fixtures and oracle, simulator | schema first |
| core-rust | `C/🧵️retained-command-tools`, `C/🎮️commands/🤝️engagement`, `C/🧰️kit`, `C/🎭️modes/✏️edit`, `C/🦀️.rs` command table | `previewResult` command, dispatch, stale drawing, dimmed consumed objects. |

Order: oracle schema and fixtures → kernel-commits job form → core-rust engine and editor → shape-edit assets.

## 6. Existing openings in `scene.host`

Today `construct.hosted` cuts the host and keeps no record; `scene.host` (`E/🔎️index`, `host_at`) cannot know where a hole is.

- **Record**: the host element keeps property `openings` in its `cad.attributes` set: JSON `[{"from","to","sill","head"}]`, each a fraction 0..1 of the host's length (along its axis) and height. Fractions survive move, rotate and scale. `construct.hosted` appends to the existing list and must keep the host's other `cad.attributes` (`attribute_property_set`, `C/🧰️kit/🦀️.rs:859`, rewrites the whole set, so merge before writing).
- **Reading**: `cad_commit_scene` (`C/🧰️kit/🦀️.rs:801`) has the pane model; it fills a new `CommitScene.openings: HashMap<id, Vec<Opening>>`. `Host` carries them; the record from `scene.host` gains `"openings":[{"from","to","sill","head"}]` in metres (along the axis from `start`, above `base`). The index is rebuilt by revision already.
- **Guard**: new call function `overlaps(openings, from, to, sill, head)` → bool (open intervals, so touching is allowed, tolerance 1e-6). The door and window tools use it in their confirm guard and tone.
- **Refusal (new)**: `opening-overlaps` — "the opening overlaps an existing opening of {subject}" / "die Öffnung überschneidet eine vorhandene Öffnung in {subject}". `construct.hosted` checks it, so it holds without the guard.
- **Undo**: record and cut are the same `SetElement`, one step.
- **Limits**: deleting a door leaves the hole, so the record stays. A boolean that consumes the host creates a new element without the record. Walls cut before this change have none.
- **Fixtures**: scene-effects (host with openings, rotated and scaled host), commits (overlap refused, touching accepted, second opening appended), one reload-and-undo test in `C/🧪️tests/🔬️unit/🧱️hosted-openings`.

## Open points

- Whether `DispatchAction` from a window command keeps the window id (flow passes it in `args`; do the same).
- Provisioning `cadquery-ocp` on all four environments through `repo tools` is unverified.

## 7. Implementation plan: openings (first)

`X` = owner is not core-rust.

| # | File | Change |
|---|---|---|
| 1 | `I/🧬️schema`, fixtures (X oracle) | `overlaps` call function; `openings` in the `scene.host` record; cases of section 6 |
| 2 | `I/🦀️.rs` (~`:195`) | `CallFunction::Overlaps`, wire name `overlaps`, 5 arguments |
| 3 | `I/🧮️evaluate/🦀️.rs` (~`:376`) | arm: true when any `[from,to]×[sill,head]` intersects the arguments by more than 1e-6 on both axes; absent list → false |
| 4 | `E/🧲️scene/🦀️.rs:48` | `pub struct Opening {from,to,sill,head: f64}` (metres); `CommitScene.openings: HashMap<String, Vec<Opening>>`, default empty, `with_openings(map)`, so `CommitScene::new` keeps its signature; new `host_frame(object, …) -> Option<(start, end, thickness, height)>` moved out of the index |
| 5 | `E/🔎️index/🦀️.rs:71,128-156,390` | `Host.openings`; use `host_frame`; `host_at` adds `openings` |
| 6 | `C/🧰️kit/🦀️.rs:801` | `cad_commit_scene` reads `cad_pane_models(snapshot, children).model(pane)` (`🧭️transform/🦀️.rs:135`), parses the `openings` text of each element's `cad.attributes` (fractions) and converts with `host_frame`; unreadable text → no openings |
| 7 | `C/🧰️kit/🦀️.rs` `replacement_entries`, `keep_foreign_property_sets` | on reshape, merge the previous `cad.attributes` properties the new set does not name |
| 8 | `E/🚫️refusal/🦀️.rs` (X kernel-commits) | `OpeningOverlaps => "opening-overlaps"`, EN and DE of section 6 |
| 9 | `E/🏗️construct/🦀️.rs:162` (X kernel-commits) | refuse overlap with `request.scene.openings[host]`; push `("openings", text of old + new fractions)` on the host's created object |
| 10 | door and window assets (X shape-edit) | confirm guard and tone use `overlaps` |
| 11 | `E/🧪️tests/🧲️richness`, `C/🧪️tests/🔬️unit/🧱️hosted-openings` | fixture-driven; second opening appended, other attributes kept, undo restores, reload keeps |

Unverified: whether move/rotate/scale keeps `cad.attributes` (copy builds a new element from the `CadObject` and likely drops it).

## 8. Implementation plan: union preview

| # | File | Change |
|---|---|---|
| 1 | `I/🧬️schema`, `🔮️results` fixtures, oracle (X oracle) | `result` item and root, `solid.union {targets}`, union cases |
| 2 | `I/🦀️.rs` | `DisplayItemSpec::Result {id, role}`, `ExprPathRoot::Result` |
| 3 | `I/🧮️evaluate/🦀️.rs` | resolve `result.*` from a value supplied by the session |
| 4 | `E/🔀️solids/🦀️.rs` (X kernel-commits) | `union_job(scene, targets, …)`: fold of `boolean_job_sync` / `step_boolean_job_sync` (`K/🔀️boolean-transform-and-copy/🦀️.rs:37,50`), `step(cx) -> Working{done,total} | Ready(Result<Replacement, CommitRefusal>)`; `derived_results` as its own last unit |
| 5 | new `E/🔮️result/🦀️.rs` | `ResultKey`, slot map behind a `Mutex`, `want`, `run_slice(cx, scene)`, `cancel`, `take(key)` |
| 6 | `E/🦀️.rs` (`commit_command_finish`, `commit_compiled`) | action `solid.union`: cached outcome when the key matches, arm when computing, refusal when refused |
| 7 | `E/🖼️display/🦀️.rs` | `result` item → edge segments of the cached shapes, dimmed outlines of consumed objects, stale tone |
| 8 | new `C/🎮️commands/🔮️preview-result/🦀️.rs` | `PreviewResult {window_id}`: scene from `doc`, `run_slice`, emit effect or `ui_scope` |
| 9 | `C/🦀️.rs:145`, `C/⌨️command-from-action/🦀️.rs:109`, `C/🧭️app-manifest/🦀️.rs`, `C/🪟️editor-and-interaction-scope/🦀️.rs:212` | register `previewResult` |
| 10 | `C/🧵️retained-command-tools/🦀️.rs` | add to the tool ids, engagement ids and publication contracts (no lanes); `latest_wins_target` returns the window id for `PreviewResult`; its `step` passes `cx` to the slice |
| 11 | `C/🎮️commands/🤝️engagement/🦀️.rs` | after each session change: key compare, `want`, `DispatchAction`; abort cancels |
| 12 | `C/🧰️kit/🦀️.rs` | commit path reads the slot |
| 13 | `C/🎭️modes/✏️edit/🦀️.rs` | computing row, refusal row, cancel control |
| 14 | `solid.booleanUnion` asset (X shape-edit) | `result` item, readout rows, new commit action |
| 15 | tests | key and slot unit tests; session fixtures; one app test: a `worldPointerMove` sent between two hops is served before the job ends; ignored p95 timing |

To check while implementing (read or first test, not assumed):

- A retained tool with no publication lanes, and a `DispatchAction` in its emission, are accepted.
- The kernel job and `Brep` are `Send`; otherwise the slot is thread-local and needs the guest to stay on one thread.
- Ids drawn by `next_id` at compute time are still free at commit (same revision), or the commit renames them.
- Whether each hop appears in the command history; it must not.

## 9. Pending from other agents

- energy-structure: after release, core-rust removes the now dead branches in `E/🦀️.rs` (`base_plate_from_surface`, `commit_from_2_points_and_height`, their two dispatch arms at `:1219-1228` and doc comments at `:910`, `:1198`).
