# Pre-compile review, 2026-12-22

Static review by reading only: no cargo, no build, no tests. E = BIM `✏️editor`, G = `E/🧵️gestures`. A clean result here is not a compile result.

## Covered

- All Rust under the BIM plugin changed today: parse check with `rustfmt --emit stdout` (all parse).
- Whole crate graph, resolved from each `Cargo.toml` and `#[path]` mount: unmounted files, imports, direct `semio_*` dependencies.
- Heuristic scans of call arity, struct literal fields and extended enums (`SnapKind`, `Mode`, `Feed`, `ModelMutation`). These only catch gross mismatches.
- Commands (139 at the time): args-bridge arm, refresh-scope row, EN/DE label keys, fault codes of refusals.
- Read in full: `📋️clipboard`, `clipboard-actions`, `view-actions`, `wall-joins`, `flip-openings`, `match`, `corner`, `views`, `plan/🔖️markers`, `play-app/🔄️refresh-scope`; `picks` and `import-issues` while still fresh.
- Read in part: world window (mesh cache), `Shown::of`, `render/🗺️plan` `clipped`, select handles.

## Fixed by the reviewer

| Error | Fix |
| --- | --- |
| `schedule` window and `view-actions` imported `…_snapshot::…::snapshot::values::X`, which does not exist | import from `…_schema` |
| move-storey crate used `bim_model_tests` (BimConfig) without depending on it (about 20 files) | dependency, testkit feature and dev-dependency added to its `Cargo.toml` |

`Cargo.lock` was not edited for that dependency; cargo adds the line on the next unlocked build.

## Sent to owners

| Owner | Finding | State |
| --- | --- | --- |
| tools | same wrong import in `match` and `wall-joins`; test paths of corner/match/wall-joins one `../` too deep | fixed by owner |
| tools | `flipOpenings` reached hidden openings (`clipboard::visible`) | fixed by owner, with a test |
| guidance | `snap_group` match lacked `SnapKind::Free` | fixed by owner |
| gestures | select tests used `mut_any_5` without the dependency (forwarded by tools) | no longer reported by the dependency scan |
| gestures | removing a corner of a triangle does nothing and says nothing | fixed by owner (`bim.tool.corner-minimum`), not compiled or re-reviewed |

## Noted, not sent

- `flipWalls`, `attachWalls`, `splitWall`, `storeyUp`/`storeyDown`, `placeElements` act on the raw selection, including elements the window hides.
- `corner`: if trimming one of the two walls fails, only the other is trimmed. Not checked whether `trim_extend` can fail apart from "already there".

## Not reached

- Types, borrows, lifetimes and trait bounds in `G/🦀️.rs` (`world_pages`, `step_of`, `preview`, `settle_taken`), `G/🧲️snap`, `G/🎯️select`, `G/🧭️session`, `G/🪟️opening`, field tables, manifest.
- Test files beyond mounts, imports and dependencies.
- Behaviour of gestures (chain, transform, snap, opening, annotate), schedule cell editing, set-field, hosted openings and joins after copy.
- Files still being written at the end (manifest, set-view, import-issues and others, 06:44 to 06:45): only the scans and a parse check.
- Framework Rust and TypeScript.

## Second round (all by reading; nothing compiled or run)

### Fixed by the reviewer
| File | Error |
| --- | --- |
| `E/🧵️gestures/🦀️.rs`, `conceal_hidden_selection` | borrow error: the hide and isolate slices borrowed from `ctx` were still alive when `ctx.selected` was taken mutably. They are copied with `to_vec()`. |

### Behaviour bugs sent to owners, both reported fixed
| Owner | Bug |
| --- | --- |
| gestures | `dispatch_on_shown` refused `engagementSubmit` and the `cursor*` commands with `bim.selection.hidden` when everything selected was hidden, so a new point could not be typed. |
| tools | an explicit id list naming only hidden selected elements fell back to the rest of the selection (`deleteSelection {ids:[B]}` deleted A). `ctx.named` now returns `Result`; the changed call sites were re-read and use `?`. |

### Covered, no further error found
- Gesture dispatcher (`🧵️gestures/🦀️.rs`), session, snap, select, opening: types and borrows.
- Every construction of `BimDispatchCtx` (only `new` and `..default()`), `dispatch_on_shown`, picks and its paged answer, `📋️schedules/⏱️live` with `table_over`, `table_rows`, `current`, `Demand::element`, `with_view_deferred`, `step_cold`, `finish_cold`, `adopt`, `read_rendered`.
- Viewer (`plan_layer`, `interaction_scope`, hide/isolate commands), `Shown` and `SolidCache` in `🖌️render`.
- `🚪️io/📄️natural-file` and the editor's natural-file methods, the IFC `🌊️stream` cursor.
- stdio DXF `📐️drawing` and PDF import `📐️drawing`. The DXF glob re-export is fine: `use super::{build_entity, build_vertex}` sees the `pub(crate)` items through `pub use snapshot_wire_codec::*`.
- `include_str!`/`include_bytes!` paths of the BIM plugin all exist.

### Cargo.toml and mirrors
No dependency added this round, so the lock file needs nothing from this review. No unresolved module mount in the BIM crates. The `pack` hits of the dependency scan are false positives (`semio-framework-pack` has the library name `pack`). The two unmounted files are `[[test]]` targets.

### Noted, not changed
- `E/🧵️gestures/🦀️.rs`: a leftover docstring ("The hide and isolate lists of the addressed window") now sits on `cursor_start`.
- Five `include_str!` paths in older stdio tests (ifc `laws-1`, dwg export) do not resolve from their own folder. These files were not changed today.
- The module and import scan covered the BIM crates only; the stdio drawing modules were checked by hand.

## Third round: framework patches (static reading only, nothing built)

Covered: `ifc-large-files-1222.patch` (07:09 version, 23 files, applied to a scratch copy, no rejects) and `open-window-1222.patch` (1 file). Both pass `git apply --check` against the live tree at 07:15.

Compile errors found: none in either patch. Checked: borrows in `poll_page` and `receive_pages`, the event-lift `action` lift, the host poll-events serializer arm, serde and value attributes, re-exports, every constructor of `NaturalSourcePrepare`, the streamed cursor against `NaturalFileDecodeCursor`, `Send` bound of the stream; for open-window the match arm bindings, constants, `DslValue` accessors and `push_owned`.

Behaviour: page boundaries, exact multiple of the page size, empty file (refused on both sides), cumulative acknowledgement and cancel match between the TypeScript driver and the guest.

Sent to the IFC author (a056a83a4f20ee192), neither blocks:
1. Staged pages can linger after an early return in `drive_raw_media`; the next control turn then fails.
2. Decode takes 4096 bytes per step (about 24,000 turns for 96 MiB, not measured).

Not done: the browser driver has not crossed a real guest; the turn grant of the browser host was taken from the host-driver policy, not traced; JSON fixtures were not searched exhaustively; open-window: that a deferred `focusWindow` is intercepted was not traced through the drain.

Rebuilding after `ifc-large-files-1222.patch` (it changes `events.wit`): no checked-in bindings exist. The host `bindgen!` and guest `wit_bindgen::generate!` regenerate during the Rust build; the jco transpile is regenerated when the components are built, e.g. `repo dev playground bim react prototype` (`serve-bim-playground.sh`). Plugin components built before the patch must be rebuilt for a host built after it.

## Fourth round: `file-actions-1222.patch` (static reading only, about 3 minutes)

Go. One compile error fixed in the patch: the PDF test harness still called `advance_original_reserved_natural_source` without the new `action` argument (author told). Checked: implementers of `NaturalFileStream`, callers of the changed signatures, `finish_step` on the IFC cursor, the `Send` bound of the mapping future, imports of the natural-file job, the new job fields and match arms. The file-action path publishes one emit at the end, so cancel or failure applies nothing; a settled source is replaced by the next file action. Open point, unreachable while no editor declares `FILE_ACTIONS`: an error from `file_action_stream` leaves the job step as `Err` instead of `fail(...)`; whether the instance survives that was not traced.

## Fifth round: `file-action-job-test-1222.patch` and `ack-fault-1222.patch` on top (static reading only)

Go for both. One compile error fixed in `ack-fault-1222.patch`: the PDF test harness lacked the new `notice` argument of `advance_original_reserved_natural_source` (author told).
Checked: the `RetireOwned` impl of the notice slot (`ArcLeaseRetirement` bounds), constructors of both `NaturalSourceWireAck` types and the WIT ack on both sides, `funded_ack` call sites in the patch, default `take_notice` against `IfcStream` and the BCF `IssueStream`, the TypeScript driver (reads `notice`, no exact-key check), no digest or channel version over `reactor.wit` found by search, no size checks on the guest in the natural-source test.
Not checked: the new test law was not read against every helper signature. Note: the notice slot's `Arc` is dropped outside the retirement ladder (job `notice` field and settled guest).
The surface fixture gains two dependencies, so `Cargo.lock` needs those lines.

## Round 6: grouping and view schema patches

Read only, nothing compiled. grouping, view-schema and view-schema-editor apply in that order with `git apply` on a fresh copy of the live bim folder.

Fixed in `grouping-1222.patch`:
- `joining`: `protocol::Mutation` to `protocol::ColdMutation`, `accepts_on` docstring moved back.
- IFC group import: `contains_key(*group)`.
- select Escape: a stale entered-group id no longer counts as entered.

Fixed in `view-schema-1222.patch`:
- `ViewPatch` merge and touched use `storey` again.
- view-linework markers pass `None` as the text measure.
- examples checks read `row.on` instead of `row.storey`.

Framework questions on grouping:
- Clipboard: copy and cut do get the window configuration when the request's view names a window (`🧵️instance/🖼️render/📥️staging/🏷️reserved-jobs/🦀️.rs:232`, `📜️declaration/📋️clipboard/🦀️.rs:45-57`). Without a window nothing is treated as hidden.
- Config and model change from one command: accepted, published one lane after the other (`typed-operation-unit/🦀️.rs:505-530`). Undo reverts the model only; the entered group stays in the config, and a stale id counts as not entered.
- `BimConfig` is persisted local-only (`🧬️schema/📶️state/🦀️.rs:7`), so other users are never put inside a group. It applies to all of this user's windows of the document.

Sent to a9053ce1f39e331bf, open:
- IFC export skips view-hosted annotations without a note.
- `storey_of` returns a view id for view-hosted annotations.

Not checked: compilation, most test code, TypeScript type check, lock dependency lists. DXF, gbXML, viewer and bridge consumers of the changed fields were only searched by text.

## Round 7: three pieces already live

Read only, nothing compiled.

1. IFC view annotations: one compile error fixed live, `anchored` in `📥️import/🏗️ifc/🪧️annotations` did not match `AnnotationAnchor::WallAxis`. Export module, `site_of` lifetimes, `filter_map(AnnotationHost::view)`, import borrows, `storey_of` and the schema4 test: no further problem found.
2. `BimConfig.concealing`: no compile error found. Config plus window-config change from one command is accepted: `typed-operation-unit/🦀️.rs:521-537` publishes config first, then window config, and publishing app config does not make the captured window config stale.
3. Test code of grouping and the view patches: module, dependency, enum, struct-literal and arity scans over the 17 changed test files show only name collisions with local closures. The merged `Rig` reads correctly. Argument types were not checked.

Open behaviour:
- a764df08dea71fa53: `concealing` entries are never removed when a window closes, so a closed window's hidden elements can keep refusing a windowless delete or cut with `bim.selection.hidden-elsewhere`.
- a9053ce1f39e331bf: `🧩️entities/🪧️notations` lines 181-187 fill measured, printed and lock difference only for storey-hosted annotations; view-hosted ones show nothing.

Update: a9053ce1f39e331bf fixed the notations point live; the new `shown` helper and its crate dependencies read correctly (not compiled).

## Round 8 (22 Dec, about 09:15; read only, nothing built; no BIM crate compiling yet per native-check-1222h1.log)

- Live concealing change (only open windows count for delete, notice names the window) and its table: no compile error found.
- `edit-text-1222.patch`: no compile error found. Record `meta:text-edit` with `textEdit {x, y, text, multiline, name}` and the actions `engagementInput {value}`, `engagementSubmit {value}`, `canvasEscape`, `canvasDoubleClick` match the shell. Open (gestures): the transient schema facets (JSON, TS, proto, GraphQL under `✏️editor/🫧️transient/🧬️schema`) do not know `preview.edit`; they already lack `preview.running`.
- `guidance-1222.patch`: changed here. `file-import.size` was in the Rust table only (123 rows against 122 in the fixture, so the notice law fails on the live tree too); added the TS row and the fixture row to the patch. Checked on a copy: Rust equals fixture, TS covers every row. Open (guidance): the new German sentences say "Sie", the rest of that table says "du".
- `git apply --check` of both patches together: passes on the live tree.

## Round 9: `context-pick-1222.patch` (22 Dec, about 11:10; no live Rust edited, nothing built)

**GO** for applying. No Cargo.toml touched, no lock entry needed.

- Fixed in the patch: `Rig::context` returned a `Step` where `drive` takes `(Step, Preview)`; three test literals of `CanvasPointerDown` lacked the new `context` field. `git apply --check` passes, the 10 files parse with rustfmt.
- Read and fine: `#[value(default)]` keeps presses without `context` decoding; record `contextPick` and action `canvasPointerDown {context: true}` match the host; selection uses the left click's hit test, shown (hidden and isolated) filter, group expansion and leaving of the entered group; a running gesture returns early on host and guest; the pick runs only on a context menu.
- Open for the author: in a sheet window a left click selects a viewport, a context click selects nothing, and because the meta record now claims the secondary button, a right press no longer reaches the sheet's select tool either. Example: sheet with two viewports, one selected, right click the other: the menu is for the first.
- Minor: a context click on a handle of the selection can select an element lying under the handle, where a left click would take the handle.

## Round 10: section-pick-1222.patch (go)

Read only, at the 11:09 version of the patch: `git apply --check` passes, the changed Rust files parse, nothing compiled or run. No `Cargo.toml` touched, no lock entry needed. I changed nothing in it.

- Index: `SectionPick::at` queries `SpatialGrid`; the pick is memoized per model and lists. No document scan on a pointer move.
- Linework: hover reuses the view linework already demanded by the window; no new computation.
- Storey line: a drag past 4 px still sets the height; a click without drag now picks.
- Menu: both new sheet rows have EN and DE.

Open with the author (not blockers):
- `section::unlined_lines` (section window `🦀️.rs`) clones the whole drawing and scans `opening_frames` and `spaces` on every hover render and selection highlight. Example: moving across a large section rebuilds this once per hovered element. Memoize it, or read the paths from `SectionPick::paths_of`.
- Delete and duplicate drop only what the window's hide and isolate lists conceal. Elements hidden by design options, worksets or view categories stay in a selection made elsewhere (or through group expansion) and are acted on although the section does not highlight them. Example: select a group with one member in a hidden workset from the section, press delete.

Update after Round 10: the author changed `unlined_lines` to build regions only (no drawing clone). Read: all `PlanLinework` fields set, `PlanBounds` is `Copy`, `git apply --check` passes. Still go; the hover-cost point is reduced to the scan of openings and rooms.

## Round 11: shown-selection-1222.patch (requested by a764df08dea71fa53; no-go until the pointer-move cost is fixed)

Read only: `git apply --check` passes, nothing compiled or run, patch unchanged by me. Signatures and call sites (`resolve_selection`, `conceal_hidden_selection`, `lets_show`, `drawn_of`, `with_document_demand`, test helpers) show no compile error.

- Sent: `canvasPointerMove` publishes `[Artifact, WindowTransient]`, so every pointer move with a selection now runs `drawn_selection` (demand sync and a scan of the view linework; in a section also openings and spaces). Before, it returned early when nothing was hidden.
- Sent (minor): shift-click in a plan drops selected elements of other storeys.
- Another storey and a crop counting as not shown is consistent with "only what the window draws"; it is a product choice, not a bug.
- Copy and cut computing the drawing in a fresh session costs a full inference per copy on a large model; needs the framework hook to pass the instance owner.

## Round 12: shown-selection-1222.patch version 2 (go)

Read only, 11:32 version: `git apply --check` passes, nothing compiled or run, patch unchanged by me.

- Compile: no error found. Checked the changed signatures (`visible_in_options`, `world::visible`) against their callers, the helper signatures the kit now uses against their definitions, crate dependencies (kit-core and window crates already have them; no `Cargo.toml` change), and module paths.
- Pointer-move blocker from Round 11 is gone: the check is per element; setup is over storeys and views only.
- Option and workset defaults and host inheritance match the `option-scope` inference.
- Unproven until compiled and run: `what_a_view_draws_is_what_its_window_says_it_shows` (authored extent against real linework) and the 100 ms bound.
- Known limits stated by the author stand (authored extents at crop and section box; shift-click drops unshown ids).

## Round 13: edit-port-1222.patch (go)

Read only; `git apply --check` passes, nothing compiled or run.

- Fixed in the patch: `🛬️retained/recipient.rs` `payload()` capped one envelope at the batch constant and would have loosened to 1 MiB; it now uses the per-operation constant (13 files).
- Compile: the Rust uses of the batch payload constant are covered, the new constant is re-exported where it is imported from, module paths and test APIs in `atomic-actor-send.rs` match.
- Both sides: Rust and TypeScript decoders agree (262,144 per operation, 1,048,576 per batch); hub and store use the same decoders, so they must be rebuilt together. An older build refuses the larger batch.
- Memory: history replay and recipient buffers stay bounded by one operation or one 1 MiB message.
- Edge: a history replay body of 1,048,568 to 1,048,576 bytes passes the codec but the guest port refuses it (frame header).
- Not checked: hub socket frame overhead and database behaviour near 1 MiB, the tests themselves.

## Round 14: bounded-edits, and whether undo data counts against sync limits

`bounded-edits-1222.patch`: GO by reading (15:43). Nothing changed by me. Not compiled.

Verdict on the dispute: for every sync limit only forward operations count. a764's pre-check is right. The underlay session's reason for spreading chunk removal is wrong.

| Path | Undo data travels? | What limits it |
| --- | --- | --- |
| Live send (worker, hub) | No. `mutation_envelopes_from_edit_since` writes an empty inverse | 262,144 per operation, 1 MiB per batch |
| History replay on reopen | No. `event_log` uses the same function | same |
| Undo or redo | No. A `Revert`/`Reinstate` transition carries mutation ids only (`undo_lane_position`) | 8,192 dependencies per batch; admitted edits have under 2,000 rows |
| Persisted worker outbox | No for guest envelopes (exact bytes kept). The TS fallback `toWireEnvelope` would carry an inverse; not traced that Rust guest envelopes never take it | hub outbox |
| Store admission before recording | Forward only (`for_gesture_iter`) | 258,048 per operation, 983,040 per edit; row count includes inverse rows (65,536) |
| Saved document (SPR, `write_backwards_section: true`) | Yes | 16 MiB archive with whole history, 100,000 operations per edit |
| Guest to host invocation result | Yes, `mutations` and `inverse_group` each carry it | 8 MiB each, an `assert!` in the frame codec |

Delete 2,500 elements, undo, reload, local and hub: fine by reading. The delete is one operation of ids (under 258,048), the undo is one id, replay sends those two. Undo records sit only in the saved document and the invocation result, both far above this. Not run; the local-only persistence medium was not traced.

For the underlay session: drop the 1 MiB bound on removed content for sync. Keep some bound only for the 8 MiB invocation result (several MiB of chunk bytes, encoding overhead not measured). Spreading removal over several edits does not shrink the saved document. `edit-port-1222.md` item 1 ("forward and inverse envelope bytes") and the underlay `design-1222.md` lines 77 and 119 read as if inverse counted; the envelope's inverse is empty.

Lead, not confirmed: `result_from_last_edit` (`🏪️stores/📥️staging/📨️dispatch`) clones the whole edit's inverse into every forward mutation. If a BIM command with many rows takes that path (BCF import), the result grows quadratically and could hit the 8 MiB assert at a few hundred rows. Test: import about 1,000 issues.
