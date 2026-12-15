# WFC 3D (`s.wfc.wfc3d`) Production-Readiness Audit

Read-only audit. No source files, git state or working tree were modified.

Paths below are relative to the artifact root `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/` unless stated otherwise. `ed` means `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/`, `sch` means `🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/`.

## Verdict

Not production-ready. The document model, mutations, solver wiring and tests are substantial and free of stubs. The blockers are in authoring, not in the engine:

1. A 3D slot graph cannot be authored in 3D. Height (`z`) and `depth` are not reachable from the UI, the 3D preview is read-only with no picking, and tile geometry can only be reset.
2. The example picker discards the authored document without undo.
3. Several schema fields have no mutation at all, and the command bridge silently fills in missing arguments.

Stub check: no `todo!`, `unimplemented!`, `TODO`, `FIXME` or `#[ignore]` in production code under the 3D artifact or `⚙️engine`. The two `#[ignore]` tests (`ed/📚️examples/🧪️tests/🧩️outcome/🦀️.rs:144`, `sch/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs:178`) are asset generators and are intentional. Panics appear only in tests and in `expect` calls on invariants.

## Ranked findings

### Blocker

| # | Finding | Location | One-line fix |
|---|---|---|---|
| B1 | Slot `z` cannot be set in the UI. `create-slot` and `move-slot` args omit z (UI sends only x/y). The bridge defaults `create-slot` z to 0. The drag tool never moves z. | `ed/🎭️modes/✏️edit/🪟️windows/🕸️graph/🦀️.rs:147,149` (args `x_arg, y_arg` only); `ed/🔗️graph-view-and-editor/🦀️.rs:221-231` (`z: number("z").unwrap_or_default()`, `z: number("z")`); `ed/🛠️tools/✋️drag/🦀️.rs:5` ("a drag never moves a slot along z") | Add a z field and a 3D elevation control (or a 3D gizmo) to the graph and preview, and let the drag tool take a z delta. |
| B2 | Slot `depth` cannot be set or edited in the UI. `resize-slot` has no depth arg. `create-slot` always gets `depth = 1.0`. | `ed/🎭️…/🕸️graph/🦀️.rs:150` (`resize-slot` args: width, height only); `ed/🔗️…/🦀️.rs:226,232` (`depth` from args or default) | Add a depth arg to `create-slot` and `resize-slot` in the graph command definitions. |
| B3 | Tile geometry cannot be authored. `change-tile-media` takes only `tileId` and always writes `unit_box_media(None)`. The UI label is "Reset Tile Media". `create-tile` sets `TileMedia3d::default()`. Schema `tiles[].media` (mesh positions/indices/color and meshChild) has no authoring path. | `ed/🦀️.rs:149` (label "Reset Tile Media"); `ed/🎛️command-vocabulary/🦀️.rs:39` (`ChangeTileMedia { tile_id }`); `ed/🔗️…/🦀️.rs:364,367` | Add a mesh payload (or a primitive picker plus mesh import) to `change-tile-media` and `create-tile`, with a schema and fixtures. |
| B4 | The example picker replaces the authored document outside the undo ledger. Choosing "No example" (empty id) also reloads the boot example. Work is lost with no undo. The action is only marked destructive. | `ed/🔗️…/🦀️.rs:331-334` (`SetActiveExample` → `load_document_effect`); `ed/🧰️examples-and-graph-edit/🦀️.rs:11-21` (empty id → two-room corridor), `:25-32` (`LoadDocument` "OUTSIDE the undo ledger") | Route example loading through an undoable replace (one history row) or add a confirmation that snapshots the current document first. |

### Major

| # | Finding | Location | One-line fix |
|---|---|---|---|
| M1 | Schema fields with no mutation: `tiles[].label` (rename), `rules[].allowed`, `rules[].relation`, `rules[].tileAId/tileBId`, `edges[].relation`, `edges[].fromSlotId/toSlotId`. The 17-kind mutation union has create/delete/connect/disconnect and pin/unpin, but no update for these fields. Editing a rule's `allowed` means delete and recreate. | `sch/🔣️.json` (`tiles`, `rules`, `edges` items); `sch/🧬️mutations/🔣️.json` (oneOf of 17 kinds) | Add `ChangeTileLabel`, `SetRuleAllowed`, `SetRuleRelation`, `SetEdgeRelation` (and endpoint rewire) mutations with fixtures and inverses. |
| M2 | Rules cannot be forbidden from the UI. `create-rule` args are id, tileAId, tileBId and relation, with no `allowed`. The bridge hard-codes `allowed` to true when the arg is missing. Negative exceptions are unreachable. | `ed/🦀️.rs:177-181` (`create-rule` args); `ed/🔗️…/🦀️.rs:246-252` (`flag("allowed").unwrap_or(true)`) | Add a boolean `allowed` arg with a select (allow / forbid) and default it in the UI, not in the bridge. |
| M3 | The command bridge silently replaces missing or malformed args with defaults via `unwrap_or_default()`. Examples: missing seed becomes 0 (220), missing `tileId` on pin uses the active tile (240, 359), missing weight becomes 1.0 (244), missing `allowed` becomes true (251), empty relation becomes `adjacent` (355), missing ids become `""` (221-251). Mutation validation catches some of these, not all. | `ed/🔗️…/🦀️.rs:204-260` (`command_from_action`) | Return a `Fault` for any required arg that is absent or empty; keep defaults only for optional args declared as optional in the arg schema. |
| M4 | Free-text ID entry everywhere. Slot ids, tile ids and rule tile ids are typed by hand (`ActionArgDef::text`), not picked from the document. This is error-prone and fails the accessibility goal. | `ed/🎭️…/🕸️graph/🦀️.rs:103-160` (`slot_arg`, `tileId`, `fromSlotId`, `toSlotId` as text); `ed/🦀️.rs:177-181,149` | Use `ActionArgDef::select` populated from `document.slots`/`document.tiles`. |
| M5 | Stringly-typed payloads violate schema-first. `CommitFill { payload_json }` and `NodeGraphEdit { operations_json }` carry JSON strings, not typed schema payloads. | `ed/🎛️command-vocabulary/🦀️.rs:51,58` | Replace them with typed, schema-described payload structs and generate the decoder from the schema. |
| M6 | 3D view is read-only with no picking, selection or gizmo. The preview says "selection_json carries no ids". The 3D camera is persisted as 2D `x/y/zoom`, and there is no orbit or pose state. `change-camera` has no rotation or distance fields. | `ed/🎭️…/🪟️windows/🧊️preview/🦀️.rs:275-276,316`; `ed/🎛️command-vocabulary/🦀️.rs:45` (`ChangeCamera { x, y, zoom }`); `ed/🎚️config/🦀️.rs:109-112` (camera_x/y/zoom) | Enable pick/selection of slot ids in the World3d window, and persist a 3D camera pose (position, target, up, zoom). |
| M7 | Fill restarts on every base change and every reconfigure, with no debounce. Each edit cancels and restarts the solve. | `ed/🎭️…/🛠️tools/📑️fill/🦀️.rs:331-334` (`rebase: Restart`, `reconfigure: Restart`) | Debounce restarts (for example 150 ms) and keep the last settled solve visible while the new one runs. |
| M8 | Performance: the fill run clones the whole snapshot and tile list on every framework step. | `ed/🎭️…/📑️fill/🦀️.rs:774,795,807` (`snapshot.clone()`, `tile_ids.clone()` inside `run`) | Hold `Arc<Wfc3dSnapshot>` and `Arc<[String]>`, or move the values out with `std::mem::take`, instead of cloning per step. |
| M9 | Performance: every mutation apply clones the whole document. | `sch/🔺️diff/🦀️.rs:155` (`let mut next = base.clone()`); `ed/🎚️config/🦀️.rs:137`; `ed/🫧️transient/🧬️schema/🧬️mutations/🦀️.rs:68` | Apply diffs in place on `&mut Wfc3dSnapshot` and keep the clone only for the inverse. |
| M10 | Performance: preview lookups are O(slots × assignments) and O(slots × tiles) per render. `assigned_tile` is a linear scan, and `tiles.iter().find` runs per slot. | `ed/🫧️transient/🦀️.rs:81-83`; `ed/🎭️…/🪟️windows/🧊️preview/🦀️.rs:215-220` | Build a `HashMap<slot_id, tile_id>` and a `HashMap<tile_id, &Tile>` once per render. |
| M11 | Performance: the full scene is rebuilt on every fill tick. `publish` calls `child.preview(0)` each tick (`ed/🛠️…/📑️fill/🦀️.rs:610,736`). `render` rebuilds `meshes_json` and `instances_json` from scratch (`ed/…/🧊️preview/🦀️.rs:312-316`). Verify the cost of `child.preview(0)`, which may rebuild the full domain state. | `ed/🎭️…/📑️fill/🦀️.rs:603-616,736`; `ed/…/🧊️preview/🦀️.rs:312-316` | Publish a delta per tick (the `instances_delta_json` lane already exists) and rebuild the full scene only on settle. |

### Minor

| # | Finding | Location | One-line fix |
|---|---|---|---|
| m1 | `instances_json` and `instances_delta_json` both run the same solved-slot pass per render. | `ed/…/🧊️preview/🦀️.rs:226-229,235-238` | Compute the solved set once and derive both lanes from it. |
| m2 | `set-slot-positions` diff is O(P·S) (`base.slots.iter().any` per position, and the modification check). | `sch/🧬️mutations/🎯️set-slot-positions/🔺️diff/🦀️.rs:10,21` | Build a `HashSet` of slot ids once. |
| m3 | `canonical_insertion_index` clones every id per insertion. | `sch/📸️snapshot/🦀️.rs:173-175` | Compare borrowed `&str` ids without cloning. |
| m4 | `drag` tool checks `base.slots.iter().any` per dragged node (O(N·S)). | `ed/🛠️…/✋️drag/🦀️.rs:24` | Build a set of slot ids once. |
| m5 | English-only status pluralization ("Solved 1 of 1 slots."). The German branch is fine. | `ed/…/🧊️preview/🦀️.rs:335-336` | Use a plural-aware message per locale. |
| m6 | Untranslated fallback string in a user-visible path. | `ed/🔗️…/🦀️.rs:410` (`"Unknown body: {body_key}"`) | Route through `LocalizedLabel` with a German string. |
| m7 | Stale/leaked naming in docs: "Puzzle 3d" and "energy" in the fill module doc. | `ed/…/📑️fill/🦀️.rs:2` | Rename the comment to match the WFC design. |
| m8 | Dead variable `_cells`. | `ed/…/📑️fill/🦀️.rs:675` | Delete the line. |
| m9 | Duplicated `#[cfg(test)] pub use` line in the inferences shim. | artifact root `🦀.rs:262-263` | Remove one line. |
| m10 | Four `extern crate semio_os_kernel as …` aliases to the same crate (`dsl`, `protocol`, `store`, `vcs`). | artifact root `🦀.rs:9-12` | Keep one alias per name actually used and remove the rest. |
| m11 | Empty facet placeholders (`🎮️commands/📌️.empty.md`, `🎬️actions`, `🎚️config`, `👥️presence`) say "declares no specific items", while commands are declared in code. Confusing for readers. | `ed/🎮️commands/📌️.empty.md` and siblings | Delete the placeholder facets or regenerate them from the declared set. |
| m12 | Key-binding context for the artifact's tools is not declared (zero keyboard handlers in the 3D artifact). Hotkeys come only from the framework. | artifact tree (grep: 0 hits) | Declare keybindings for fill, drag, undo and redo in the artifact manifest. |

## Editability matrix (schema field → mutation → UI)

Mutations: 17 kinds (`sch/🧬️mutations/🔣️.json`). The UI column refers to `ed/🎭️…/🕸️graph/🦀️.rs` (command definitions) and `ed/🦀️.rs` (tile, rule and pin args).

| Schema field | Mutation | UI control | Status |
|---|---|---|---|
| `snapshot.seed` | ChangeSeed | `change-seed` arg `seed`, default 0 (graph:160) | OK, silent default (M3) |
| `slots[].id` | CreateSlot / DeleteSlot | `create-slot`, `delete-slot` (text id) | OK, rename missing (M1) |
| `slots[].x`, `y` | MoveSlot / SetSlotPositions | `move-slot` (graph:149) and drag tool | OK |
| `slots[].z` | MoveSlot (z optional) | none (B1) | **Blocker** |
| `slots[].width`, `height` | ResizeSlot | `resize-slot` (graph:150) | OK |
| `slots[].depth` | ResizeSlot (depth optional) | none (B2) | **Blocker** |
| `slots[].pinnedTileId` | PinSlot / UnpinSlot | `pin-slot`, `unpin-slot` (graph:158-159); tile id typed as text | OK, text entry (M4) |
| `edges[].id` | ConnectSlots / DisconnectSlots | `connect-slots` (graph:151-157), text id | OK |
| `edges[].fromSlotId`, `toSlotId` | ConnectSlots (no update) | connect args (text); canvas wire gesture | Partial (M1, M4) |
| `edges[].relation` | ConnectSlots (no update) | connect arg only | **Major** (M1) |
| `tiles[].id` | CreateTile / DeleteTile | `create-tile`, `delete-tile` | OK |
| `tiles[].label` | CreateTile (no update) | create arg only | **Major** (M1) |
| `tiles[].weight` | ChangeTileWeight | `change-tile-weight` (graph/ed) | OK, silent default (M3) |
| `tiles[].media` (mesh, meshChild) | ChangeTileMedia (reset only) | "Reset Tile Media" only | **Blocker** (B3) |
| `rules[].id` | CreateRule / DeleteRule | `create-rule`, `delete-rule` | OK |
| `rules[].tileAId`, `tileBId` | CreateRule (no update) | text args | Partial (M1, M4) |
| `rules[].relation` | CreateRule (no update) | relation arg | **Major** (M1) |
| `rules[].allowed` | CreateRule (no update) | none (always true) | **Blocker-level** (M2) |
| `schema` (string) | none in UI | none | Acceptable if constant; confirm |

Editor-only state (not document content): camera (`ChangeCamera`, x/y/zoom) and active tile (`ChangeActiveTile`) are config, which is correct. Interaction and selection are ephemeral and fine.

## Interactivity

- Tools: `fill` (run job with framework pause/resume/step/abort, labels at `⏯️tool-run/🏷️actions-labels/🦀️.rs:189-192`) and `drag` (node drag). Two tools. OK.
- Windows: `wfc-graph` (2D plan, shared with `wfc2d`, no z/depth) and `wfc-3d-preview` (read-only World3d, no picking). See B1, B2, M6.
- Undo and redo: the framework ledger covers mutations. Example load bypasses it (B4). Drag yields one undoable transaction (`ed/🛠️…/✋️drag/🦀️.rs:5`). OK except B4.
- 3D camera: `camera_json` frames the document bounds (`ed/…/🧊️preview/🦀️.rs:265-270`). The user cannot orbit or persist a pose (M6).
- Picking and gumbal: none in 3D. Graph canvas picks slots (`SelectionMethod::Pick`, `ed/🦀️.rs` interaction block).
- Keyboard: none declared in the artifact (m12).
- Commands folder: `🎮️commands/📌️.empty.md` (m11).

## Features promised by the README (`✏️s/🔌️plugins/🀄️wfc/README.md`)

- Load a bundled example: implemented (3 examples; `ed/🦀️.rs` `setActiveExample` select arg). Clearing the selection restores the boot example, matching the README. But see B4.
- Author tiles and adjacency rules: partially. Tile geometry, tile label, rule `allowed`/`relation` and edge relation cannot be authored (B3, M1, M2).
- Solve via fill with progress, pause, resume, step, cancel: implemented through framework tool-run actions. Cancel and restart on edit (M7).
- Solves produce a preview: implemented (read-only `wfc-3d-preview`).
- Model, seed and pins are document content: implemented in `sch/🔣️.json` (`seed`, `pinnedTileId`). Seed UI has a silent default (M3).
- "Pin Solution" is a bitmap-editor action, not 3D. Not applicable.

## Performance summary

Whole-document clones per mutation (M9), per fill step (M8), and per example load (B4). Quadratic lookups in preview (M10) and set-slot-positions diff (m2). Full scene rebuild per tick (M11). Fill restart storm on edits (M7). Document size is capped by admission (`maxRows: 512`, `maxEdges: 4096`, `maxWork: 65536` in `✏️s/🧑‍💻dev/🎭️variants/🀄️wfc/🚀️entry/🟦️.ts`), which limits the practical impact today. Treat as major before raising the caps.

## i18n

Good overall. `LocalizedLabel::native(en, de)` requires both strings for every label, and the panel and status helpers switch on `Locale`. Gaps: m5 (pluralization), m6 (untranslated fallback). Identical labels such as "Relation" and "Id" are acceptable proper nouns or loanwords. No German strings are missing elsewhere in the 3D artifact.

## Not verified

- The React UI for `wfc3d` (framework prototype and the framework's World3d controller under `🧰️framework/🔨️modules/🧊️3d/`). Accessibility, focus order and ARIA could not be checked from this repo's Rust artifact. The framework viewer's orbit controller exists, but its use by this artifact was not traced.
- `child.preview(0)` cost (M11) is estimated from the call sites, not profiled.
- The engine's solver complexity was not benchmarked. Engine code has no stub markers.
- No tests were run (read-only audit).
