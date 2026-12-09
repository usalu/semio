# BIM Tool Interactivity Audit (2026-12-06)

## Summary

1. Each BIM pointer move is one synchronous retained-command step (`BimCommandWork`, 7.5 ms bounded contract, no checkpoint or cancel). It calls `with_inference`, which runs `try_sync` and deep-compares the whole `ModelSnapshot` first.
2. Every move also snaps against all storey elements and grids: ids are cloned, and there is an O(n²) pairwise intersection over the carriers.
3. Each preview is JSON-encoded per move, decoded per render, and the full window body is re-rendered. Moves are sent one at a time through a promise-gated host lane.
4. Door, window, component, split, reshape and sweep previews run `accepts` (a full mutation diff) on every move.
5. Commits clone the whole snapshot (`finish_cold`, and `apply_diff_cold` in `begin_sync`), so each edit costs O(model).
6. Every gated sync bumps the session epoch, which probably cancels an in-flight cold analysis or export on the same instance. This needs a test to confirm.
7. No BIM test asserts gesture latency. The only timing test is an ignored release benchmark on `session.update` with a 15 ms median assert.
8. Progress and cancel exist only for analyse, export-model and export-schedule-csv. Pointer tools have none.
9. Reusable framework pieces are `⏱️trace` (latency, watchdog), lane budgets of 1/2/4 ms with an 8 ms ceiling, draw's stepped query jobs, and CAD's record-count load budget. BIM's declared 7.5 ms exceeds the 1 ms interactive lane.
10. `🧱️block` has no pointer or gesture code. CAD's world-pointer-move is a cheap state machine, but its mesh cache records a 40 to 80 ms per-hover re-tessellation it has since fixed.

## Report

Root: `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor` is abbreviated **E**. Inference is **I** (`.../✳️any/🧬️schema/💡️inferences`). Gestures are **E/🧵️gestures**.

### 1. Pointer-to-mutation path

- Host: `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/👆️pointer-lane/🟦️.ts:61-87`. `createCanvasPointerGestureLane` coalesces moves into one owed batch with at most one send in flight, gated on the dispatch promise. Each move therefore waits for the guest round trip.
- Command: `E/🎮️commands/↔️canvas-pointer-move/🦀️.rs:12-19` (`canvas_pointer!` macro at `E/🎮️commands/🖱️canvas-pointer-down/🦀️.rs:20-43`). The payload declares only `x,y,width,height,modifiers`. The host sends `samples`/`worldSamples`, which are not read, so intermediate samples are dropped.
- Retained job: `E/🗃️io-and-retained-commands/🦀️.rs:44-51` (`bim_bounded_contract` → `bounded_first_step(..., 1 work, 7_500 µs)`) and `:61-103` (`BimCommandWork::step`). Tool IDs run through `BimCommandJobFactory` (`:148-176`). The step builds `BimDispatchCtx::new` (`E/📮️dispatch-context/🦀️.rs:33-51`), decodes the window transient, and calls `record_mutations` (`I/🕸️model-graph/🧳️instance/🦀️.rs:95-111`). It returns `CompleteWithEphemeral`, so the move never touches the document.
- Gesture run: `E/🧵️gestures/🦀️.rs:316-323` (`run`) → `settle` (`:334-336`) → `settle_taken` (`:338-367`).
  - `:346` calls `with_inference(instance, snapshot, …)`.
  - `:361` calls `preview.to_text()` (JSON).
  - `:363-365` writes `transient_out` only if the text changed.
  - `:293-305` `emit_of` turns the step into mutations, a selection effect and a utility arm.
- Inference access: `I/🕸️model-graph/🧳️instance/🦀️.rs:42-69`. `with_inference` → `lend` → `session.try_sync(snapshot)` → `shown()` (borrowed on success).
- Session: `I/🕸️model-graph/📡️session/🦀️.rs`:
  - `:194-201` `begin_sync`: line 197 is `previous == snapshot`, a deep compare; line 198 is `apply_diff_cold(pending, previous)`, which clones and compares again.
  - `:181-185` `begin`: gated when the diff touches no READS.
  - `:226-246` `step_cold`: returns early when gated.
  - `:255-287` `finish_cold`: line 274 `epoch += 1`; line 280-282 `previous = snapshot.clone()` when not gated.
  - `:347-350` `complete`; `:352-380` `adopt` (line 356 full `project` when stale or first).
- Re-render on transient change: `E/🖥️play-app/🦀️.rs:318-340` decodes the preview with `Preview::from_text` (`E/🖍️marks/🦀️.rs:78-84`), then `render_body` (`:65-70`) calls `with_view_inference` (a second deep compare) and `plan::render_over` (`E/🎭️modes/✏️edit/🪟️windows/🗺️plan/🦀️.rs:136-152`), which rebuilds all records on each render.

Per move, with no commit, the cost is: one snapshot deep compare in the gesture settle, another in the render, a full window-body rebuild, JSON encode and decode, and the tool's own snap or preview work.

### 2. Tools (registry `E/🧵️gestures/🦀️.rs:37-91`)

| Tool(s) | Source | Per-move hot path | Commit path |
|---|---|---|---|
| Wall, wall arc, beam, beam arc, curtain wall, grid, railing, ramp, measure (`chain`) | `E/🧵️gestures/🧱️chain/🦀️.rs` | `event` Move `:251-255` → `snapped` (snap, see §3) ; `preview` `:266-291` (arc flatten `:227-230`) | `wall()` `:63-71` → `Step::write` → `accepts` (`session/🦀️.rs:207-209`), `mint`, O(walls) count |
| Slab, slab from walls, ceiling, ceiling from space, roof (`area`) | `E/🧵️gestures/🧩️area/🦀️.rs` | Move `:160-165` snap only | Down `space_at` `:102-132` clones the snapshot (`:111`) and runs a probe inference (`:113`); `room_at` `:134-156` the same (`:139-141`) |
| Window, door, void (`opening`) | `E/🧵️gestures/🪟️opening/🦀️.rs` | Move `:110-111` → `candidate` `:95-106`: `nearest_host`, `name_of(openings.len())`, **`accepts(CreateOpening)` per move** (`:102`) | `:118-122` |
| Column, space, stair (`point`) | `E/🧵️gestures/📍️point/🦀️.rs` | not read | not read |
| Component family (`component`) | `E/🧵️gestures/🪑️place/🦀️.rs` | Move `:243-245` → `candidate` `:167-185`: `mount()`, snap, **`components.values().filter(family).count()` O(components)**, **`accepts(CreateComponent)`** (`:182`) | `down` `:187-200` |
| Select (plan/section/sheet) | `E/🧵️gestures/🎯️select/🦀️.rs` | Move `:293-300` snap for handles only; marquee updates `current` | pick on up |
| Move, rotate (`transform`) | `E/🧵️gestures/🚚️transform/🦀️.rs` | Move `:170-172` → `target()` (not read) | Up writes one move |
| Copy, mirror, array, radial array (`duplicate`) | `E/🧵️gestures/👯️duplicate/🦀️.rs` | Move `:279-281` snap; `marks` `:219` | Up |
| Offset, trim, extend, align, split (`reshape`) | `E/🧵️gestures/✂️reshape/🦀️.rs` | preview `:330-339`: `offset_marks` `:238-249` calls **`accepts` per move** (`:244`); `split_marks` `:287-310` **`accepts` per move** (`:304`); `align_marks` ghosts each selected id | Up |
| Split wall (`split`) | `E/🧵️gestures/🔪️split/🦀️.rs` | Move `:42` → `Cut` `:35` **`accepts` per move** | on click |
| Sweep (baseboard) | `E/🧵️gestures/🧷️sweep/🦀️.rs` | Move `:90-91` → `candidate` `:70-86` **`accepts` (`:82`) per move** | on click |
| Dimension, tag, note, leader (`annotate`) | `E/🧵️gestures/📏️annotate/🦀️.rs` | Move `:307` ; preview `:328` | `:162` clones snapshot and diffs (not confirmed as per-move) |
| Frame: column tilt, curtain grid, cell | `E/🧵️gestures/🏗️frame/🦀️.rs` | Move `:62` | on click |
| Route (MEP) | `E/🧵️gestures/🌀️route/🦀️.rs` | not read in detail | on enter |
| Viewports (sheet) | `E/🧵️gestures/🖼️viewports/🦀️.rs` | Move `:146` | on up |
| Typed line | `E/🧵️gestures/⌨️typed/🦀️.rs`, `session/🦀️.rs:122-129` | no pointer; one `advance` per Down/Up/Move | per line |
| Overlay marks | `E/🧵️gestures/🫧️overlay/🦀️.rs` | per render (`render_body`) | n/a |

Every tool's Move path runs `ctx.snapped` (`session/🦀️.rs:153-158`), which calls `snap` on each move.

### 3. Snap cost (`E/🧵️gestures/🧲️snap/🦀️.rs`)

- `storey_elements` `:55-82` iterates whole collections (`walls`, `curtain_walls`, `columns`, `beams`, `slabs`, `roofs`, `stairs`) and filters by storey. It clones every id and every corner vector.
- `grid_segments` `:84-87` iterates all grids of the building.
- `candidates` `:89-119`: every candidate calls `source.to_string()` (`:51-53`). Pairwise intersection over all carriers `:108-117` is **O(k²)**, with k = walls + beams + grids on the storey.
- `snap` `:136-152` calls `candidates` and then filters.

This is the single largest per-move cost after the snapshot compare.

### 4. Existing tests

Functional tests only. No latency or budget asserts in gestures or commands.

- Gesture harness and app: `E/🧵️gestures/🧪️tests/🔬️unit/🦀️.rs` (`every_utility_of_the_registry_arms_a_tool_that_owns_a_gesture`, `a_utility_switch_drops_the_gesture_in_progress_without_a_trace`, `the_preview_round_trips_through_the_transient_text_and_an_empty_one_is_no_text`, `drawing_four_walls_placing_a_window_and_dragging_the_storey_top_re_infers_the_walls_and_the_window_frame`).
- `E/🧵️gestures/🧪️tests/🧷️app/🦀️.rs` (`two_clicks_of_the_wall_tool_write_one_wall_in_one_undoable_row_through_the_mounted_app`, `a_move_shows_the_preview_in_the_window_transient_and_never_touches_the_document`, `escape_cancels_the_chain_and_a_double_click_ends_it`, `switching_the_utility_cancels_the_gesture_of_the_window`).
- Per tool, in each `🧪️tests/🔬️unit/🦀️.rs`: chain (`created_wall`, `moving_shows_the_rubber_band_and_its_length_but_never_writes`, `a_railing_is_written_whole_when_the_polyline_finishes`), area, opening (`away_from_every_wall_nothing_happens`), place (`moving_shows_the_ghost_of_the_family_and_never_writes`), select (16 tests), transform, duplicate, reshape, split, sweep, annotate, snap, typed (21 tests).
- Pointer commands: `E/🎮️commands/↔️canvas-pointer-move/🧪️tests/🔬️unit/🦀️.rs` (refused outside a route), `E/🎮️commands/🖱️canvas-pointer-down/🧪️tests/🔬️unit/🦀️.rs`.
- Session timing: `I/🕸️model-graph/🧪️tests/📈️incremental/🦀️.rs:115-148`, `one_wall_move_in_511_walls_and_64_windows_updates_in_under_15_ms`. It is `#[ignore = "release benchmark"]`, times `session.update` (not the gesture path), and asserts a 15 ms median only in release. `element-solids` test `:143-149` has a 20 s bound.

### 5. Progress and cancellation

- Pointer gestures: none. Each is a single step with `checkpoint_resume: false` (`E/🗃️io-and-retained-commands/🦀️.rs:79-103`). Escape cancels the gesture logically, not the inference work.
- `exportModel` `E/🎮️commands/📤️export-model/🦀️.rs:181-195`: `Analysis::advance_cold` with fuel, `cancel_cold`, `fraction()`. Progress and cancel are real here.
- `analyseModel` `E/🎮️commands/🔎️analyse-model/🦀️.rs` (step): polls `read_rendered` and returns `Progress` until a render has recorded the revision. It does not drive inference itself, so it depends on renders happening.
- `exportScheduleCsv` `E/🎮️commands/📊️export-schedule-csv/🦀️.rs:147`: synchronous `with_inference`, wrapped in a job.
- Funded stepping `I/🕸️model-graph/📡️session/🦀️.rs:214-223`: `ModelInferenceSession::step` returns `UnsupportedOwner` for any ungated run. It appears to be a stub. `Analysis::advance` (`I/🕸️model-graph/🧳️instance/🦀️.rs:218-246`) uses it.

### 6. Framework reuse

- Latency and watchdog tracing: `🧰️framework/🔨️modules/⏱️trace/🦀️.rs:1-8`, `⏱️trace/🐕️timers-and-watchdog/🦀️.rs:6` (RAII latency guard), `:145` (`finish_at` returns a `CallbackVerdict`, which is observational and does not preempt).
- Lane budgets: `🧰️framework/🔨️modules/🧵️job/🕰️clock-identity-and-budget/🦀️.rs:185-198`. Interactive 1 ms / 2e6 fuel, user-visible 2 ms, background 4 ms, hard 8 ms ceiling.
- Admission contract: `🧰️framework/🔨️modules/🎯️action-bus/🦀️.rs:271` (`INTERACTIVE_MAX_STEP_MICROS = 8_000`), `:288` (`bounded_first_step`), `:316` (validation: strictly below 8000).
- Microsecond budget test: `🧰️framework/🔨️modules/🧵️job/⏱️budget/🧪️tests/🔬️tool-job-microsecond-budget/🟦️.ts`. It checks deadline arithmetic and clock conversion against fixtures, not wall time.
- CAD: `✏️s/🔌️plugins/📐️cad/.../✏️editor/🧪️tests/🔬️unit/📈️load-budget/🦀️.rs:62-72` budgets records, not time. `.../🧪️tests/🔬️unit/🎚️engagement-commit-and-render-probes/🦀️.rs:131-148` is a wall-clock render probe.
- CAD world pointer move `.../🎮️commands/🤝️engagement/🦀️.rs:206-216`: state machine plus emit, no inference. `runtime_of` (`.../🎭️modes/✏️edit/🪟️windows/🎚️config/🦀️.rs:351-357`) rebuilds the runtime per call. CAD's mesh cache `.../🎭️modes/✏️edit/🦀️.rs:126-135` documents a 40 to 80 ms per-hover re-tessellation, since fixed.
- Draw `✏️s/🔌️plugins/🖍️draw/.../✏️editor/🖐️gesture-owners/🦀️.rs`: bounded operation slots `:98-118` (`admit_live`), stepped query cursor `:170-187`, and `DrawingPointQuery` `:233-251`. This is the closest model to a stepped, cancellable tool hot path.
- Block `✏️s/🔌️plugins/🧱️block`: no pointer or gesture code exists in the repo.

### 7. Top 10 performance risks

1. **Deep compare of the whole model on every pointer move and every render.** `I/🕸️model-graph/📡️session/🦀️.rs:197` (`previous == snapshot`), `I/🕸️model-graph/🧳️instance/🦀️.rs:64-69`, and `🗂️map-core/🦀️.rs:8` / `📸️snapshot/🦀️.rs:73-77` (derived `PartialEq` over page vectors, no pointer-equality shortcut).
2. **Snap rebuilds and pairwise-intersects every element on each move.** `E/🧵️gestures/🧲️snap/🦀️.rs:55-82`, `:108-117`, `:51-53`, called from `E/🧵️gestures/🧭️session/🦀️.rs:153-158`.
3. **Epoch bump on every gated sync, probably cancelling in-flight export or analysis runs.** `I/🕸️model-graph/📡️session/🦀️.rs:227` (`run.epoch != self.epoch` → Cancelled), `:258` (stale finish ignored), `:274` (bump on every non-error finish, including gated). Export steps through `advance_cold` (`E/🎮️commands/📤️export-model/🦀️.rs:182`). Needs a test.
4. **Whole-snapshot clones on commit and sync.** `I/.../📡️session/🦀️.rs:280-282` (clone on every non-gated finish), `:198` (`apply_diff_cold` clones previous), `I/.../🧳️instance/🦀️.rs:98` (`record_mutations` clones state), `E/🧵️gestures/🧩️area/🦀️.rs:111,139` (probe clone on click).
5. **Per-move JSON round trip and full window-body re-render.** `E/🧵️gestures/🦀️.rs:361-365` (encode), `E/🖍️marks/🦀️.rs:78-84` and `E/🖥️play-app/🦀️.rs:338` (decode per render), `E/🖥️play-app/🦀️.rs:65-70` (render_body with second deep compare), `E/🎭️modes/✏️edit/🪟️windows/🗺️plan/🦀️.rs:136-152` (records rebuilt).
6. **Host round trip gates every move.** `🧰️framework/.../📐️Canvas2dHost/👆️pointer-lane/🟦️.ts:61-87` (one send in flight), with `samples` dropped by `E/🎮️commands/🖱️canvas-pointer-down/🦀️.rs:20-35`.
7. **Full mutation validation (`accepts`) on preview moves.** `E/🧵️gestures/🪟️opening/🦀️.rs:102`, `🪑️place/🦀️.rs:182` (plus O(components) count), `✂️reshape/🦀️.rs:244,304`, `🔪️split/🦀️.rs:35`, `🧷️sweep/🦀️.rs:82`.
8. **Declared budget exceeds the interactive lane and cannot be preempted.** `E/🗃️io-and-retained-commands/🦀️.rs:44-47` (7.5 ms, one work unit, no checkpoint) versus the framework's 1 ms interactive lane (`🧵️job/🕰️clock-identity-and-budget/🦀️.rs:185`). The watchdog is observational (`⏱️trace/🐕️timers-and-watchdog/🦀️.rs:145`).
9. **Cancelled or faulted runs force a full plan walk.** `I/🕸️model-graph/📡️session/🦀️.rs:199` (`begin_full`), `:269-272` (`stale = true`, engine reset), `I/🕸️model-graph/🎯️dirty/🦀️.rs:145` (`_ => true`, conservative for unknown kinds).
10. **`analyseModel` polls and the funded stepping path is a stub.** `E/🎮️commands/🔎️analyse-model/🦀️.rs` (Progress until `read_rendered`), `I/🕸️model-graph/📡️session/🦀️.rs:214-223`.

### 8. Not verified

- `point`, `route`, `transform.target()`, `nearest_host`, `mount()`: hot-path cost not read.
- Whether `DslRecord` rejects or ignores the extra `samples` fields.
- Whether a committed pointer move triggers a render through `with_view_inference` (`PREVIEW` vs `DOCUMENT` session).
- Risk 3 is read from code only and needs a test that runs an export while moving the pointer.