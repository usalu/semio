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

## Round 15 (2026-12-23): assembly and first mount, read only

Source: frozen tree `/Users/ueli/.l/3f08/c/b8c38b53d30b`. Short names: E = the BIM model editor folder, S = its subset folder, P = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`. Nothing was compiled. No further assembly or mount failure was found.

| Check | Verdict | Where |
| --- | --- | --- |
| Viewer tool proofs match factory and tool ids (8 of 8) | holds after the live fix | S/👁️viewer/🦀️.rs:41, :530 |
| Editor proofs, two factories, publication contracts | holds, all built from BIM_TOOL_IDS | E/🖥️play-app/🦀️.rs, E/🗃️io-and-retained-commands/🦀️.rs |
| Command ids and text keys unique (145) | holds | E/🦀️.rs command table |
| Argument categories name real commands (38), no repeated arm | holds | E/📋️manifest/🦀️.rs:94 |
| Utility ids unique (53), arm commands exist, default utility accepted by plan, world, section, sheet | holds | E/🪛️utilities/🦀️.rs:55, :122 |
| Keybindings (97): no repeated chord, every target declared | holds | manifest, utilities, gestures, gesture-keys |
| Command ids against framework action id constants | holds, no collision | 🧰️framework |
| Fault notices (153): code grammar, unique, EN/DE placeholders | holds | E/📢️fault-notices/🦀️.rs, P rules in kernel history :750 |
| Mutation verbs approved, semantic kind equals the JSON kind (221), kinds, opcodes, tags unique | holds | S/🧬️schema/🧬️mutations |
| Tool job factory execution contracts, no capacity limit on the number of tools | holds | action-bus :310, :627 |
| Window config owners | holds for plan, world, section, schedule, sheet; family windows have none, which assembly does not require | E/🖥️play-app/🦀️.rs |

Unclear, not traced to the end: describe fuel budget and descriptor size (P/🖨️describe/🛂️descriptor-emission/🦀️.rs:277), app schema descriptor, format descriptor and io entry preflight (P/🧩️extension/🛬️lifted/🌳️tree/🦀️.rs:40-72), window layouts and interaction definitions.

### Native tests

- `🌎️hub/🧩️compositions/🏙️bim/🧪️tests/🔬️surface/🦀️.rs` already calls `plugin()`: builder validation, `editor_surface`/`viewer_surface` stamping (fault notices, tool cancellation) and artifact preflight, the same assembly as `describe()`. It does not encode the descriptor or measure fuel.
- The editor fixture (`new_app_with_registry`) and the viewer's `assert_viewer_never_mutates` mount the apps, which covers factory registration and window owners.
- Added in the live tree: `every_viewer_tool_has_its_bounded_proof` in S/👁️viewer/🧪️tests/🔬️unit/🦀️.rs. No new dependency. Not compiled.

## Round 16 (2026-12-23): this morning's changes, read only against `~/.frz/bim`

No compile error found by reading. Two stale-picture bugs were real and are fixed in the live source (not compiled).

1. Sheet window (E/🖥️play-app/🦀️.rs): the key of the kept layers left out the shown sheet, so switching the active sheet at one revision kept painting the sheet before. The key now holds the active sheet and the terminology too, and a faulted inference is no longer kept (the section branch already filtered it).
2. `drawn_since` (E/🧵️gestures/🦀️.rs): within one revision it did not re-read after a view change, so the next edit was compared with the drawing of the view before. Failing case: hide w2 in a section, show all, delete w2: the section kept showing w2. It now takes the view (section: window config; sheet: active sheet) and inherits an older revision only for the same view and value. E/🧪️tests/🔬️unit/🦀️.rs covers the view switch.

Checked for staleness and found complete: section `SceneKey` with the fix (selection, config, utility, framing, empty text, overlay; language is applied at render), plan `static_layer_over` (reuses only an equal filtered linework; utility is added in `compose`). Selection is in the sheet key.

Not reviewed: the utilities table and import-issues beyond their difference to HEAD, the chrome unit test behaviour counts, the completeness test outside its new regions.

## Round 17 (2026-12-23): `view-copy-1223.patch`, read only

No compile error found. The Option, Box and record selection changes give the same demand and work as the paths they replace. Verdict: apply after fixing 1, fix 2 with it.

1. Hostile view, quadratic and unfunded (surfaces/read.rs `view_fits`): it calls `copy_extent`, which walks every `tree_windows` and `window_instances` row, on every phase-9 (native.rs) or phase-1 (read.rs) turn, also while a too-large view takes the stepped path. The schema caps (128 tree windows, 64 instances) are not enforced by `plugin_mount_surface`, only the wire length (`MAX_SURFACE_VIEW_CONTEXT_BYTES`), so tens of thousands of rows fit. Turns grow with rows, so the cost is rows squared, outside fuel. Fix:
   `let flat=size_of::<ViewModel>().saturating_add(size_of_val(view.tree_windows.as_slice())).saturating_add(size_of_val(view.window_instances.as_slice()));flat<=body&&size_of::<ViewModel>().saturating_add(view.copy_extent().1)<=body`
2. Possible stall (read.rs `copy_view`): `view_fits` compares with `body` (the admitting turn's `maximum_copy_bytes`) only. `copy_view` also needs `maximum_capacity_bytes >= heap` and `fuel_remaining >= values` (16 and more, some thousands at a full body), else returns `Ok(())` with nothing done. A turn budget below that on every turn never progresses, where the stepped cursor would. Not traced: the production fuel per refresh turn. Fix: choose the path once from the first turn's grant and fuel (store it), native only if all three hold.

Holds: cancellation is checked before either path (one chunk is bounded by `body`); the path cannot change mid-copy (source and `body` are fixed); copy and capacity are consumed exactly; ordered map clones share their root, and the output is still retired by the protocol.

## Round 18: patch stack view-copy, decode-chunk, retire-chunk (read only, nothing compiled)

Verdict: view-copy-1223 may go into the build. decode-chunk-1223 and retire-chunk-1223 may not. Details sent to a8e41d6c5e9dc654e.

- view-copy: both Round 17 findings fixed; no compile error found.
- decode-chunk: accepts unknown keys, duplicate keys and non-minimal varints that the stepped path refuses; its uncharged value tree breaks the physical-receipt law of metadata-tests.rs; refused input is decoded twice; 256 KiB in one turn is not bounded to the 8 ms slice (not measured).
- retire-chunk: ordered maps are retired natively without bound or charge (release bytes under-reported where the roots are not shared); its law covers empty maps only.
- Not checked: exact number coercion (float to u32) in both decoders; whether the refresh fixture's displaced view shares map roots.

## Round 19: commit-compute live changes for 1223d, group-label/empty-state patch (read only, nothing compiled)

- Fixed: `🧮️schedule/🧪️tests/🔬️unit/🦀️.rs` called `render` without the new `selected` argument (6 calls).
- Open: `🖥️play-app/🦀️.rs` declares `mod declared_action_law` at `🧪️tests/🚧️declared-action-law/🦀️.rs`; the file does not exist (06:39), so the test build of the crate cannot compile.
- Behaviour: topology order unchanged, outliner grouping unchanged, library as Topology keeps every existing selectable id; the schedule window is in the interaction refresh scope.
- Patch: no compile error found; reported to acbe3c89a0f6b72bc.

## Round 20 (read only, nothing compiled or type-checked)

Regenerated group-label/empty-state patch (already in `~/.frz/bim`): no compile error found.

| Patch | Applies to `~/.frz/bim` | Into 1223d |
|---|---|---|
| host-input-group-label-empty-state-1223-snapshot | already in | yes |
| view-copy-1223 | already in | yes |
| tree-window-revealed-1223 | no (fixture `tree-reveal.json` absent, projection schema JSON and 4 TS files differ from live) | Rust yes after copying the live fixture and excluding the 5 other files; TS needs a freeze sync |
| host-input-shell-notes-1223-snapshot | yes | no, until the dispatch order is fixed |

Order: group-label, view-copy, tree-window, shell-notes (only group-label and tree-window share files). On live the three not yet there apply in that order with the unsuffixed shell-notes patch.

tree-window: no Rust compile error found (lifetimes in `revealing`, `holds`, `scroll_tree_by` borrows, all `TreeWindow`, `UiTreeWindow`, `TreeWindowContainerMeasure`, `ShellDockState` literals, field catalog, TS typed wire; old recorded values unchanged because `None` is skipped, retained step counts not checked). Limits: selecting a door or window (nested under its closed wall row) or a grid does not scroll; the reveal chain starts at the storey list, not at site/building; an unmaterialised row is placed by closed-row pitch and can stop short.

shell-notes (sent to acbe3c89a0f6b72bc):
- `🖱️shell-actions`: `await shellNotes.flush()` lets a later action overtake the waiting one (only clipboard actions are serialised). Use `void`.
- Rows queued less than 1 s before a program or instance switch are dropped.
- A 16-row batch shares 65536 bytes; one large `inverseArgs` refuses all rows.
- Fine: row order, one undo step per row, a row without `commandId` refuses the batch before anything is recorded, a non-array `followedBy` is ignored. The guest has no row cap of its own beyond bytes and 512 items.

## Round 21: new BIM documents born empty

Content tests switched to the new fixture `bim_app_with_demo()` in the live tree and in `~/.frz/bim`; two tests added (empty document round trip, empty model renders in the viewer). Parse check only.

## Round 22: the two patches for 1223e (read only, not compiled)

Both apply cleanly to `~/.frz/bim`, together and in either order. Suggested order: tree-window first, then shell-notes.

### tree-window-revealed-1223-bim.patch: take it

No compile error found (outliner `branch`/`way_to`, views, `TreeWindows`, struct literals, mounted layout scroll functions, `tree_window_revealed`, TS imports). A row the user closed stays closed, because the host's open state wins over `default_open`; outer and inner lists are followed.

Remaining behaviour, none blocking:
- A selection jumps the view again when the selected row's index changes (`reveal_scroll` and `treeWindowRevealScrollV1` key on the index). Example: select a wall far down, scroll to the top, a collaborator adds a wall ordered before it: the list scrolls back to the selection.
- A row opened only because it holds the selection closes again when the selection leaves it, so rows below move.
- Classification panel with an assigned entry in two systems: the last system wins the scroll.
- Web `createTreeRevealV1`: dragging an outer scrollbar outside the tree element does not cancel a pending reveal.

### host-input-shell-notes-1223e-frz.patch: take it, all three findings fixed

1. Ordering: `shellNotes.before()` sends without awaiting, so a later action can no longer pass a queued batch. A route with fewer microtask hops than the note's (set active utility) could in theory still reach the guest first.
2. Lost rows: a batch whose instance is no longer in front is sent directly to that instance; only sealed or unloaded instances drop it.
3. Size: batches are cut at 16 rows, 48 KiB and 448 values; an oversize row travels alone.

Small remainder: rows sent directly to a background instance settle with `null`, and rows queued while a document loads are dropped as single notes were before.

### host-input-copy-boot-example-1223e(-frz).patch: take it, one small fix

Both apply cleanly. No compile error found (tag 52 in the eager decoder, paged cursor and original field plan; the exhaustive `seq` matches; `copy_document_archive`; the exchange arm; wgpu session borrows).

- Fix: `copy_document_archive` rewrites a member's owner URI with `owner.0.replace(&source, document_id)`, which replaces every occurrence. The URI is `id!kind@standard/subset`, so a source id that also occurs in the dialect (for example `bim` in `s.bim.model`) corrupts it and the copy no longer loads. Use `replacen(&source, document_id, 1)`.
- The original cannot be overwritten: the guest refuses an equal identity, the copy gets a random `copy-<14 hex>` id (52 random bits) that the host checks against the catalogue, its file path is derived from that id, and a write is refused while a session is open under it.
- Hydration: a command load accepts the log's own document id, direct members are re-owned and re-ordered as the export orders them, load records are dropped. Member artifact ids are shared between original and copy; each archive carries its own members.
- Channel version: no bump needed while all guests are rebuilt with the host. A stale guest at 26 would be admitted and fail only Save As.

## Round 23: underlay patches 0 (edit size) and 4 (underlay parts)

Read only, nothing compiled or run. Patch 0: Rust publisher, store, edit refs, importer and retention paths read; TypeScript worker, shard and shell hunks and most tests not read.

Verdict: no compile error found; take 0 and 4 together after finding 1 is fixed or accepted as a known limit. 4 alone is fine.

Fit (`git apply` on scratch copies of ~/.frz/bim): 0,1,2,3,4 apply; `tree-window-revealed-1223-bim` then fails on `editor/panels/outliner/views/🦀️.rs` (and patch 2 fails on it when tree-window goes first). Shell-notes and copy/boot apply either way (copy/boot now has the `replacen` fix). Order: 0,1,2,3,4, tree-window with that one hunk rebased, shell-notes, copy/boot.

Behaviour findings (sent to session local_c93e03d1):

1. Crash or reload between parts: nothing completes or rolls back. A new import leaves chunks that no file names: invisible, never deleted (the cascade removes only chunks of removed files) and counted against the 3 MiB limit. Only an undo while it is still the last step, or importing the same file again, gets rid of or reuses them. In the model-nearly-full replacement path (`📋️plan/🦀️.rs` line 166) an orphan chunk that the new file needs is in `gone`, so it is created again and refused as duplicate id; a replacement also leaves the underlay deleted.
2. After a cancel, redo brings the half import back (`revert_parts` leaves it on the redo stack).
3. Another own edit between two parts splits the undo in two (`step_mutation_ids` stops at a different group). An open drag makes the next part refused and `revert_parts` then refuses with `TransactionOpen`: the parts stay.

Checked, no problem: cancel or stale frontier during any part including the last one (the phase stays `Parts` because `next_part` is always `Some`), part id parsing, foreign edits between parts, a new underlay is not visible to others before the last part (a too-large replacement removes it for them until then).

Tree-window was regenerated after round 22: the view now keys the reveal on the element, so the jump-back finding is fixed and the new signatures match their call sites.

## Round 24: 0a-hub-batches and 0b-document-extent (sealed state)

Read only, nothing compiled or run.

Fixed: the local catalog write (`ShellHost/🛂️directory-route/🔶️catalog`, `writeLocalDocumentRef`) had no size guard, so keep, a copy, an agent-created document and every change of a background instance could replace the last version that opens. Applied to `~/.frz/bim`; patch `1223e/0c-local-catalog-size-guard-frozen-1223.patch`. It returns `false`, so the person gets the generic "not persisted" refusal, not the size text.

Open:
1. No warning and no save status for documents without a folder binding, including hub documents (`open-document` returns at `!persistToFolder`). A hub document can grow past 8 MiB unnoticed.
2. A large IFC opened from the start goes through genesis replacement, which is never measured (`measured` only reaches file actions). No size check found: if the replacement itself succeeds (not verified), it is accepted, the folder save is then refused with the notice, and it is lost on close.
3. "Export Document" still writes archives above 8 MiB that do not open (known).
4. Limits below 8 MiB on reopening, not covered by the guard: an owned member envelope above 256 KiB (`document-archive-load` phase 1); the wgpu native kept-document restore reads at most 4 MiB (`🗂️kept-open.rs`, `DOCUMENT_ARCHIVE_CONTIGUOUS_REOPEN_MAXIMUM_BYTES`).
5. 0a: no duplicate or reorder problem found (requeue keeps batch order and dedupes by id). New: the native actor now sends several frames without waiting for an ack, so a refused first frame also gets its dependent frames refused; the wasm actor did that already.

Compile: no error found. The exact-size refusal texts of 2-underlays (EN and DE, placeholders, row indices) are consistent.

## Round 25: 0d document limits

Take. The Rust line in `kept-open.rs` compiles by reading and nothing downstream assumes 4 MiB; the patch applies to `~/.frz/bim` after 0c (check only, not applied by me). TypeScript skimmed, tests not run by me. Note: documents without a folder now have their whole archive read and measured after each change burst.

## Round 26: hole bridge patch (live-base/hole-bridge-frozen-1223.patch)

Read, plus a Python copy of the algorithm fuzzed against exact areas. Nothing compiled or run in the repo.

**Verdict: take it, with one more condition in the reflex-vertex loop.**

- Compile: no error found by reading (the `sees` closure's borrow ends before `nodes.duplicate`).
- Wrong area with the old code / with the patch (3000-4000 cases per kind): separate axis-aligned holes 75 % / 0.8 %, triangle holes 94 % / 3 %, jittered grid 69 % / 0.4 %, exact grid and separate random holes 55-70 % / 0 %.
- Remaining cause: two reflex vertices at the same angle; the first in ring order wins, but it must be the nearest to `mp`. In `bridge_hole`: keep `best_distance`, accept when `angle < best_angle || (angle == best_angle && distance < best_distance)`. With it: 0 failures on all axis-aligned, non-touching kinds. Smallest failing case: 10x8 plate, holes [7,8]x[4,7], [5,6]x[3,6], [2,4]x[1,2]. Add it to the fixtures.
- Still wrong with that fix: holes that touch each other (about 70 %; already 2897/4000 with the patch vs 3542 before), and aligned holes in a rotated plate (rotated integer holes 70/3000, rotated exact grid 310/3000: rounding breaks the exact collinearity tests). Rotated holes without alignment: 0. A slab of a rotated building with a grid of openings can hit this; triangulating in the element's local axes would avoid it.
- Termination: every loop turn removes a node or counts towards the stop. 500 aligned windows: correct, 3002 triangles; 5 s in the Python copy (50/125/250/500 windows: 0.02/0.13/0.76/5.4 s), so it grows faster than quadratically there. Ear clipping does this, not the patch (the patch adds one ring scan per hole). Rust time not measured.
- Order of holes (largest x first), ray direction (+x) and orientation are right.
- Other users: the framework mesh (extrude, panels, sweeps), roof, and BIM envelope, linework, joins, wall sweeps call it; only mesh passes holes among those read. Vertex order is unchanged; only triangle order can differ. Snapshot tests on triangle order were not searched exhaustively.
- Tests: the four fixtures' areas and counts are hand-derived and independent; the three.js earcut oracle also reads the fixtures. The random test uses `check`, which is independent. None of them covers the tie case.

## Round 27: design for documents above 8 MiB (large-documents-1223.md)

Checked by reading `~/.frz/live-1223`. Nothing built, run or measured.

**Verdict: write the patch, not exactly as designed. Do the changes 1-7.**

Holds: the page receiver exists and checks order, extent, framing and SHA-256 and reserves backing as pages arrive; the command load already takes paged parents (`begin_command_document_archive_load`); the replacement is built aside; cancel and instance close retire the pages; phase 8 of the history decoder compares one earlier id per step, as the design says.

Changes:
1. **Saving is not proven.** Law 1 opens only, yet step 2 moves the save guard to 32 MiB. Add: open 32 MiB, edit, save, reopen. `ReadDocumentArchive` still builds the whole archive in one turn.
2. **The guard is per destination**, the minimum over what can reopen the document: hub (16 MiB), folder history (4 MiB today), Merge (8 MiB), headless run. Merge matters: `ShellHost/.../admission/document` merges every folder read-back of an open document, so a document above 8 MiB breaks at the first external change.
3. **The quadratic check needs the hash index now**, not after measuring. 32 MiB at 500 B per edit is about 2e9 comparisons; the record limit (file bytes / 11) lets a hostile file demand about 4e12.
4. **One-step head read.** `verified_history_head` collects the whole history byte by byte and decodes the head snapshot in one turn. It contradicts law 5. Fix with step 2 or do not raise the guard. Replay cost per edit was not checked.
5. **No 30 s timer.** An idle guest gets no turn. A second Begin with another key is refused today, so an abandoned stage blocks later stages and folder reopens. Let a newer sequence retire the older one. Every exit must retire the pages: the receiver's `Drop` asserts.
6. **Target guard.** Folder and picker loads abort when the shown document changed (`folder_witness_matches`); command-backed loads do not. Keep the witness for the staged load, or show that edits are refused while loading (not checked).
7. **Constants.** The XLSX stage `feat-restore-bound` sets `DOCUMENT_ARCHIVE_MAXIMUM_BYTES` to 16 MiB (live: 80). Tying the staged limit to it and taking theirs caps at 16. The stage folder it names is not on this machine.

Smaller solution for memberless documents: use `folder-archive-load` (Begin, Page, Finish, Publish) for every open, kept and picked too. The guest checks only schema and that the history's document id equals the Begin label; it keeps the target guard. No new command, no new action, no channel version. It needs raised limits and a browser sender. The new command is needed only for documents with members (none seen in the BIM plugin; not confirmed).

Understated or wrong: the browser has no sender of `folder-archive-load` at all (more than a codec). 64 KiB pages change the 4096 in the receiver, both codecs, the folder reader and the kernel's `REQUEST_MAXIMUM_BYTES`; keep 4 KiB first and count turns (pages are pushed byte by byte). Members stay inside the 8 MiB command. The headless `run` script also sends `LoadDocumentArchive`. Memory: XLSX admits archive x 18 for reopening, which at 32 MiB is 576 MiB, above 512; measure before naming 32.

Reuse from g1-m18/g1-m21: machines, their hub stages are not here; live has `stage-cold-pair-page`, a different lane. Nothing in steps 1 and 2 depends on them.

Undo and journal: found no use of the old route beyond the load's own cancel.

Open questions: 1 new command only for members; 2 keep the threshold (two paths already exist); 3 85 % is not enough, refuse at Begin when current memory plus a measured factor of the announced length passes the cap (I did not find the 85 % line).

Order: (a) today, alone: hash index, folder limits to the save guard's 8 MiB (documents with more than 4 MiB history save but do not reopen natively); (b) staging; (c) raise the guard after the round-trip law and the measurement.

## Round 29: 1223d scene-room and crash (frozen copy, read only, nothing compiled)

Verdict: the native check of `~/.frz/bim` may start.

- Fixed: `semio-plugin-window-transient` lacked the `semio-framework-tool-run` dependency that scene-room uses. Patch `1223d-scene-room-tool-run-dependency-frozen.patch` (applied; Cargo.toml and Cargo.lock).
- Scene-room: no other compile error found. Oversized meshes are paged, unchanged lanes keep their keys, each publication has its own room. The estimate leaves record sizes and copy charges out of the bytes; the slack covers this unless the overhead exceeds about 26 KB per node. The new law checks the estimate only, not the real reconcile job. Two scene surfaces in one window body would each get a full room.
- Crash: no compile error found. No caller can take the empty body as a valid result, receipts are retired once, the new stage filter stalls no page. A superseded committed edit stays with the displaced document; a reserved media import can be told "cancelled" for it.

## Round 28: 1223d patch 0e, and air change rate / visible transmittance (live tree)

- Patch 0e: fine for 1223d, no compile error found; the duplicate id check is quadratic.
- air_change_rate / visible_transmittance: no compile error found. Struct literals without `..` are complete, proto numbers are new, diff, inverse and validation cover the fields, unset stays unset. Nothing of the change is in `~/.frz/bim`.
- Gap: the gbXML export writes visible transmittance but no air change rate. IFC carries the rate only inside the Semio conditions record, not as a standard property.
- Not checked: whether the deleted mutation schema files that `git diff HEAD --stat` shows under the subset are intended.

## Round 30: 1223d presence-overtaken (frozen copy, read only, nothing compiled, nothing changed)

- No compile error found (stores, publication unit, window transient registry; the law itself was only skimmed).
- No endless loop: a withdrawal needs another commit, reset or store close. Presence and transient drop the value once a later operation published, so restarts are limited to earlier live operations. Window transient has no numeric limit: a slow operation can restart while newer ones keep committing and finishes when the stream pauses.
- The mutation copy is not charged to the retained ledger and is dropped plainly; nothing at runtime compares the ledger with the heap. A mutation type that must be retired through its factory would be a problem; the BIM ones are plain values.
- Closing store: the publication is withdrawn and the value dropped (window transient: closed as replaced after a document replacement).
- Interaction and selection do not have the fault: interaction writes apply directly with no captured generation; window selection goes through the window transient lane, which the patch covers.
- Window transient can publish an older state after a newer one. The "later operation published" rule was deliberately not added: BIM's window mutation replaces the whole state, and a click publishes its durable edit first, so a newer pointer move would overtake it and the rule would drop the click's gesture step for good.

## 1223e patch 8, host-input download report (read only)

Breaks the build: the new `report` field is missing in the struct literals and destructure of `ArtifactDownloadOutput` in raster (export and its test), iso16757 (step-output and the ifc-output test) and layout (export tool job), in the frozen copy and live. Delivery of the notify, crate paths and retirement are fine.

## Round 31: window transient merge (frozen copy and live identical for the two transient files, read only, nothing changed)

- No compile error found in the publication owners, the root type, the stamping in io-and-retained-commands or the gesture owner's tick.
- The preparation task is funded by a few hundred bytes and retires at once. The merge's clones are not counted.
- Escape, release and key publications are always stamped, so a late step cannot bring a cancelled gesture back. It composes with the presence patch: the retry merges onto the current root.
- Ticks are per app instance, start above the newest the window holds and cannot wrap in practice.
- Remaining small windows, all from comparing against a root that does not yet hold an unpublished write: cleared entry text can come back after an Escape; a move that sees nothing to change publishes nothing, so an older ghost can land until the next move. A tool change writes no window state, so a late older preview shows until the next move.

## Round 32: presence split, overtaking keys, gestures follow-up, cold-retire patch

Read only, nothing compiled, nothing changed.

Verdict: no compile error found; the native check may start.

Presence: hand-written `Mutation` impl, derives, macros and call sites match; the store impl blocks carry the `Mutation` bound. A publication is restarted on the current generation and its diff recomputed, so no field is lost; an empty diff is admitted. The 16-key table forgets the oldest key, so an older unpublished mutation of a forgotten key could win; this needs 16 other keys published in between (BIM has 3 plus one per workset).

Cold-retire patch: the new trait method has a default, no hand implementer lacks a method, derive locals cannot collide with `claims`, counting is linear with a fixed 8-row stack table and no allocation, the derive file stays CRLF throughout. Residual: `ArcLease` and `SharedUtf8` answer "another holder outlives" (0) when the table is full, unlike the other handles which refuse; with a 9th distinct shared allocation whose holders are all in one owner an `ArcLease` over a non-cold payload can still reach `unreachable!`. The cancel-return claim handle does not count claims.

Gestures follow-up: effects are pushed before the ephemeral publications, so the tool is armed even if a publication is overtaken. A tool key now costs one window transient publication more (not measured). Refresh scope is unchanged by it; refresh-scope fixtures and bounded proofs list no lanes.

Bug (sent to gestures, not fixed): in a schedule or family window the arm commands, Escape, Enter and typed submit now set `transient_out` (`end_entry`, `drop_ghost` in `📮️dispatch-context`), and `addressed` in `🫧️transient/📢️publication` refuses those window kinds with `window-transient.kind-unknown`, so the whole command fails (the tool is not armed). Fix: publish only for plan, world, section and sheet.

## Round 33: window-kind fix, hidden ghosts

Read only, nothing compiled, nothing changed. No compile error found (render borrows, `holds` export, the all-window-kinds law, the transient tests). `drop_ghosts` is called only by a command step; rendering only reads `ghosts_before`. `keep_entry`: every command that can reach it declares `Presence` (`worldPointerDown` reaches it only with a text edit open in a world window, which nothing opens).

Run-time bug (sent to main and gestures): `deleteSelection` declares `[Artifact]` only, but with empty ids it calls `run_key(Back)`; a running gesture that takes the key sets `transient_out`, which the framework refuses as an undeclared ephemeral publication lane. Fix: add `WindowTransient` to its lanes in `E/🦀️.rs` and check the tables that repeat them.

## Round 34: 1223d second pass (area pick), delete lane patch

Read only, nothing compiled. No compile error found. `gestures-delete-lane.patch` is applied and correct. Nothing delivered yet for the schedule headers.

Fixed in `~/.frz/bim` and live:
- `under` (select tool) compared element kinds with selected ids, so a repeated click never went deeper; it now compares ids, lists each selection once (a group is one step) and matches the selection as a set.
- `PlanPick::of` found each element's area by a linear scan (quadratic in elements, rebuilt after every edit); now a hash lookup.

Cost per move: areas are prefiltered by a spatial grid over their bounding boxes, so only elements whose box holds the point are tested (not measured). Hidden, isolated, design option, workset and view filtered elements are removed before the pick is built. A press that starts a box selects nothing by area; the area pick happens on release without a drag.

Open (sent to gestures): no test for the repeated click; with shift or ctrl over a stack the click still goes deeper instead of adding or subtracting the selected element; an element drawn by two overlapping closed lines counts as hollow there; double click does not reach an area.

## Round 35 (2026-12-23, about 12:20; static reading and scratch patch runs, nothing compiled)

E below is `.../✳️any/`. Scratch scripts: `scratchpad/review/{deps,r35,merge,sizes,lit}.py`.

### Fixed in live
- `🚪️io/📤️export/🏗️ifc/📚️ifc4/🦀️.rs`: `array` and `strings` (projection helpers) had been switched to `Vec<Note>` by the note change; back to `Vec<String>` (`Note` has no `join`, `quote` takes `&str`).
- `🚪️io/📤️export/🧊️gltf/{🌳️scene,📏️projection}/🧪️tests/🔬️unit/🦀️.rs`: `build` returned `Vec<String>`, `scene::build` returns `Vec<Note>`.
- `🚪️io/🪶️sqlite/📸️snapshot/🗄️schema/🟦️.ts`: `bim_viewport` lacked the eleven `table_*` columns; statement taken from `🗄️.sql`, both schemas now give the same `sqlite_master`.

### Open
- **Live does not compile without patch 8:** `📤️export-model/🌿️gbxml/🦀️.rs:116` calls `ArtifactDownloadOutput::with_report`, which only `host-input-download-report-live.patch` defines. That patch applies to live; on a scratch copy it leaves no literal or destructure without `report` (raster, iso16757, layout included). Not applied by me (framework, its author's).
- Schedules: `delete-schedule` removes only the schedule (`🧬️mutations/📉️delete-schedule/🔺️diff/🦀️.rs`); its viewports stay, invisible on the sheet. The UI delete (`deleteSelection` -> cascade) removes them. Example: `delete-schedule sch-doors` through the API on a model with that list on a sheet.
- Schedules: the note promises dragging a schedule from the outliner onto a sheet; I found no drag or drop for it.
- `~/.frz/bim` changed at 11:48 (after the patches of 11:25): `2-underlays-frozen` no longer applies, one hunk in `🪟️windows/🗺️plan/🧪️tests/🔬️unit/🦀️.rs:130`. Rerun `make-frozen-patches.py`. With `--reject`, all other patches of `order.md` including `live-base` apply.
- If live BIM source goes into 1223e over the sealed BIM, 18 files conflict with the patches (three-way, base `~/.frz/bim`): model `Cargo.toml`; windows sheet, section, plan, plan tests; commands export-sheets, export-model, export-model tests; gestures viewports; export ifc, sheets svg; sqlite snapshot `🦀️.rs` and `🗄️schema/🟦️.ts`; sheet-layout and its windows; model-graph dirty; diff `🟦️.ts`; analytical-members (bodies patch). All but the last come with underlays; export-model also with patch 7. The underlay svg `viewport_group` has no `kind` argument and knows no placed schedules.

### Crate sizes (my walk of `#[path]`/`mod`, tests excluded; limit 262,144, 32 files)
| tree | -bim | inferences | entities |
| --- | --- | --- | --- |
| live | 257,684 | 250,934 | 252,131 |
| sealed + patches | 235,913 | 260,051 | 253,175 |
| live + clean merges, conflicts left as live | 259,660 | 259,006 | 252,131 |

All three are above 90 %; `inferences` has about 2,000 bytes left with the patches. No crate has more than 29 files.

### Read without a finding
Schedules on sheets: tables, `layout_of` and its callers, graph parents, `TableFrame` derives, SQL, cell plan, TS entity, viewport fields and labels, place tool and button. Notes: `render` lifetimes, `Note`, `StructuralFinding`, `GbxmlNoteScan`, `owners.scan` in `read_rendered`, `Output.notes` sites. No dependency cycle, no missing path dependency.

### Not reached
TS/JSON/proto mirrors of `TableFrame`, the sheet-ink tests, conflict contents, whether the merged files compile.

## Round 36 (performance patches for 1223e; static reading and patch dry runs, nothing compiled)

- `inference-rehash-1223.patch`: accept. An empty continuation diff is the only case that carries without hashing; a non-empty diff restarts the period. No compile error found. It relies on the `DiffRegions` coverage law.
  - Existing BIM gap it touches: `record` does not make the rendered revision unreadable (`has_rendered_revision` ignores `pending`), so `settle_rendered` can finish a run over the edited snapshot with an empty diff. The next run with the pending diff corrects it. Suggested: `&& self.pending.is_none()`.
- `opening-first-picture-1223.patch`: not as written; use `opening-first-picture-1223-corrected.patch`. The job now stops at the checks but was still claimed once per revision, so a schedule window opened afterwards (drawings open, `is_current` false, `claim_background` false) stayed "updating" until the next edit. Corrected: claim looks at the stages, a job that ran to its end clears the claim, two asserts added. Not checked: whether the host polls `pending_effects` again after a refresh (it polls before the renders). A stored fault is shown by the status line before the revision is looked at.
  - Status after an edit: no outdated count found. Undo/edit during the run: the job ends on the new revision or pending diff. Exports probe their own session and `settle_rendered` demands everything.
- `regions-turns-1223.patch` (sealed): accept. `regions-turns-1223-live.patch`: does not compile (live has no `ColdClaims` / `retirement_cold_claim`); use `regions-turns-1223-live-corrected.patch`.
  - Node values with drop glue (the `Vec<usize>` grids) stay stepwise; only plain keys and values get the one-step release.
  - With today's cold-claims change, owners deriving over such an index (boolean `Edge`) become cold-releasable, so turn counts fall. Laws with exact retirement counts were not all checked.

## Round 37 (patches for 1223e, against ~/.frz/bim-1223e; reading and patch runs, nothing compiled)

- `edit-hash-1223.patch`: accept. No stale carry found: links resolved against the newest snapshot are covered, because a changed reference is itself a later write of the referring row; parents are always walked before children, so a move recorded in an older period cannot be missed; the 9th change raises the floor; changed parent lists are never carried; a sound run clears the periods.
  - Memory: each kept period holds its paths and moved keys; the first period of a never-finished run holds every node key, worst case eight times the node count.
  - Narrow gap, matters more now: `begin_sync_funded` drops `pending` before the first step. A job cancelled in between loses that diff while `previous` already holds it, so the next run sees an empty diff and carries.
- `gestures-typed-line-1223.patch`: accept. The refusal sits after `tool.line`, so typed distances of the select tool still work; `boundsMin`/`boundsMax` are already in the TypeScript scene schema. Cost: while the 3D window was never navigated, every render collects the visible solids twice.
- `views-1223-1223e.patch` (36 files): accept. `views-1223.patch` is for live and does not apply to the frozen tree. Void openings keep width and height in their kind, so clearing the override is safe; rows with unset optional values still read as empty text and stay.
  - All three apply in the order gestures, edit-hash, views with no failed hunk.

## Round 38 (compiler-style pass above dispatch-context, `~/.frz/bim`, read only)

No compile error found; nothing changed in `~/.frz/bim` or `~/.frz/bim-1223e`.

Read: gesture dispatcher (registry, owner, run/settle), window transient and publication (against the store and plugin traits), select picking, marquee and tool impl, session `ToolContext`, retained command step, play-app `BimModelApp` hooks and sheet/section keys, `dispatch_on_shown`, arm/camera/view/set-view/escape/submit commands, viewer `render_body`.

Scripted: no lifetime-less `impl` of a type with a lifetime (both trees); no `semio_*` path without its dependency; 145 command-table rows share one shape, no duplicate id.

Not read this round: area and snap, other gesture families, coordination and move-storey crates, manifest, args-bridge, the rest of play-app rendering, `bim-1223e` beyond the lifetime check. No file in the `semio-hub-bim` crates is dated today.
