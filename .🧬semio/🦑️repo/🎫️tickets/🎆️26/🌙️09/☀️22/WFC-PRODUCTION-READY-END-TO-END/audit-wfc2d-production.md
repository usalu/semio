# WFC 2D (s.wfc.wfc2d) Production-Readiness Audit

Read-only audit. No source files edited, no git commands run.

Path shorthand (repo-relative):
- `S` = `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any`
- `E` = `S/✏️editor`
- `Sch` = `S/🧬️schema`, `Mu` = `Sch/🧬️mutations`
- Abbreviated folder names are the emoji folders from the repo; line numbers are exact.

## Summary

The artifact is structurally complete: 18 document mutations with diff and inverse, retained command routes, per-mutation feature tests, and en/de labels for the main UI. It is not production-ready. Tile media cannot be authored, tiles/rules/edges have no update verbs, the only editing surface is typed palette forms and a graph canvas, and several per-edit and per-tick costs are quadratic or clone the whole document. No `todo!`, `unimplemented!`, `TODO`, `FIXME` or `#[ignore]` appears in the artifact or in `⚙️engine`.

## 1. Editability: schema field coverage

Source: `Sch/📸️snapshot/🔣️.json` (fields), `Mu/🔣️.json` (mutation variants).

| Schema field | Mutation(s) | Palette / canvas control | Verdict |
|---|---|---|---|
| `seed` | ChangeSeed | palette `change-seed` (number form) | OK (minor: number not integer) |
| `slots[].id` add/remove | CreateSlot, DeleteSlot | palette forms; canvas create not wired | OK via typed ids |
| `slots[].x/y` | MoveSlot, SetSlotPositions, DragSlots | canvas drag, palette move | OK |
| `slots[].width/height` | ResizeSlot | palette only | Partial (no canvas handle) |
| `slots[].pinnedTileId` | PinSlot, UnpinSlot | palette and canvas node label | OK (tile id typed) |
| `edges[].id` add/remove | ConnectSlots, DisconnectSlots | canvas wire/cut, palette | OK |
| `edges[].fromSlotId/toSlotId` | none (create only) | none | MISSING update (cut + reconnect) |
| `edges[].relation` | none (create only) | none | MISSING update |
| `tiles[].id` add/remove | CreateTile, DeleteTile | palette forms | OK via typed ids |
| `tiles[].label` | none (create only) | none | MISSING rename |
| `tiles[].weight` | ChangeTileWeight | palette form | OK |
| `tiles[].media` | ChangeTileMedia (clear only) | palette "Clear Tile Media" | MISSING author (see B1) |
| `rules[].id` add/remove | CreateRule, DeleteRule | palette forms | OK |
| `rules[].tileAId/tileBId` | none | none | MISSING update |
| `rules[].relation` | none | none | MISSING update |
| `rules[].allowed` | none | none (delete + recreate only) | MISSING toggle |

Seven schema fields have no mutation: `tiles.label`, `tiles.media` (author), `edges.relation`, `edges.from/to`, `rules.tileAId/tileBId`, `rules.relation`, `rules.allowed`.

## 2. Findings, ranked

### Blockers

**B1. Tile media cannot be authored, and the command drops the payload.**
- `E/🧾️command-enum-and-retained-routes/🦀️.rs:34-35` declares `ChangeTileMedia { tile_id }` with no media field.
- `E/🧭️dispatch-and-artifact-editor/🦀️.rs:100` always applies `Wfc2dTileMedia::default()` (Empty). Line 88 does the same for `CreateTile`.
- `E/🧭️dispatch-and-artifact-editor/🦀️.rs:315` parses only `tileId`.
- `E/🚀️editor-assembly/🦀️.rs:73` labels it "Clear Tile Media", which confirms the gap.
- `Mu/🎨️change-tile-media/🦀️.rs:16-18` already carries `media`, so the mutation layer is ready.
- Fix: add `media` to the command, parse it in `command_from_action`, and pass it through; add a bitmap/vector authoring tool.

**B2. No direct editing surface for tiles, rules or edges.**
- `E/📌️panels/🗿️artifact/🦀️.rs:128-138` is a pick-only tree with no controls.
- All tile and rule verbs are typed-id palette forms (`E/🚀️editor-assembly/🦀️.rs:69-100`).
- Fix: add a per-row inspector bound to the update mutations from B3.

**B3. Missing update mutations for tile, rule and edge fields.**
- `Sch/📸️snapshot/🔣️.json:96` (tile.label), `:77` (edge.relation), `:478-489` (rule endpoints, relation, allowed).
- `Mu/` has no `rename-tile`, `change-rule`, `set-rule-allowed` or `change-edge-relation`.
- Fix: add these as schema-first mutations with command, diff, inverse and tests.

### Major

**M1. Undo/redo and keyboard handling are not in the artifact.** The artifact has `history-target` and inverses, but no keybinding layer (grep finds none). Verify the framework shell and hub play app before release.

**M2. Fill pause/resume/step are not in the artifact and not tested.**
- `E/🎭️modes/✏️edit/🛠️tools/🔣️fill/🦀️.rs:2` says the framework supplies them.
- `run_definition` (`fill/🦀️.rs:308-327`) sets no pause or step flags.
- `fill/🧪️tests/🔬️unit/🦀️.rs` covers complete, fault and cancel only.
- Fix: add shell-level pause/resume/step tests, or confirm them in the play app.

**M3. Canvas selection is not reflected.** `E/🧭️dispatch-and-artifact-editor/🦀️.rs:138` passes `&[]` to `graph::render`, so the canvas never shows the shell's selection. Fix: pass the shell selection through.

**M4. Document size cap rejects all edits above 4096 items.**
- `E/🧾️command-enum-and-retained-routes/🦀️.rs:145` (`WFC_2D_RETAINED_WORK_ITEMS = 4096`) and `:195-196` (items = slots + edges + tiles + rules + 1).
- The refusal is a plain English `ValueError` at `E/🧭️dispatch-and-artifact-editor/🦀️.rs:370-371`.
- The localized notice `wfc2d.retained.extent` (`:158`) is never raised.
- Fix: raise or remove the cap, and emit the localized code.

**M5. Whole-document clone on every fill step.**
- `E/🎭️modes/✏️edit/🛠️tools/🔣️fill/🦀️.rs:754` clones the snapshot in the prepare phase.
- `:787-788` clones snapshot and tile ids on every run step.
- `:938` clones the snapshot again to build the job.
- Fix: hold `Arc<Wfc2dSnapshot>` in the run phase and borrow it.

**M6. Quadratic drag and position paths.**
- `Mu/✋️drag-slots/🦀️.rs:34` duplicate check is O(t²).
- `Mu/✋️drag-slots/🔺️diff/🦀️.rs:11` runs `any` over slots per target, and `:23` runs `contains` per slot.
- `Mu/🎯️set-slot-positions/🦀️.rs:41` duplicate check is O(k²).
- `Mu/🎯️set-slot-positions/🔺️diff/🦀️.rs:10` and `:20`, and `Mu/🎯️set-slot-positions/↩️inverse/🦀️.rs:19`, are O(n·k).
- `E/🎭️modes/✏️edit/🛠️tools/✋️drag/🦀️.rs:24` is O(records × slots × nodes).
- A select-all drag of n slots costs O(n²) per release.
- Fix: build a `HashSet` of targets and positions once per mutation.

**M7. Preview does avoidable per-tick work.**
- `E/🎭️modes/✏️edit/🪟️windows/👁️preview/🦀️.rs:239` scans the whole fill trace for each slot, so each tick is O(slots × steps).
- `:248` scans tiles per slot, so it is O(slots × tiles).
- `:160` re-encodes a PNG data URL per bitmap slot per tick, with no cache.
- Fix: precompute a tile map and index the trace by slot, and cache data URLs by tile id and revision.

**M8. English-only user-facing messages.**
- About 31 hard-coded English message lines in the `Mu/*/🔺️diff/🦀️.rs` files, for example `Mu/📐️resize-slot/🔺️diff/🦀️.rs:8` and `:11`.
- `E/🧭️dispatch-and-artifact-editor/🦀️.rs:141` and `👁️viewer/🦀️.rs:116` ("Unknown body").
- Fix: route mutation messages through localized labels keyed by code, with en and de.

**M9. Thin command-level test coverage.**
- `Mu/🎨️change-tile-media/🧪️tests/🎨️repaints/🦀️.rs` tests only the mutation layer, not the command path.
- No test drives `command_from_action` for the full verb set.
- Fix: add a table test that runs each palette verb through `command_from_action` and `dispatch`.

**M10. README and manifest disagree about clearing the example picker.** `E/🚀️editor-assembly/🦀️.rs:30` marks `exampleId` `.required()`, so the picker cannot be cleared, while the README promises that clearing restores the initial example. The fallback at `E/🧭️dispatch-and-artifact-editor/🦀️.rs:349` only applies to an empty string. Fix: drop `.required()` or correct the README.

### Minor

- **m1.** Dead code and unlocalized faults: `fill/🦀️.rs:655` (`let _cells`); `E/🕸️graph-view-args-and-gestures/🦀️.rs:126` (`wfc2d.node-graph.row` has no notice); `E/🧭️dispatch-and-artifact-editor/🦀️.rs:241` and `:342` (string faults with no notice).
- **m2.** Seed is a float form: `E/🎭️modes/✏️edit/🪟️windows/🕸️graph/🦀️.rs:160` uses `number` with a `0.0` default for a `u64`.
- **m3.** No canvas resize: `E/🕸️graph-view-args-and-gestures/🦀️.rs:132-149` handles move, connect, cut and delete only.
- **m4.** Panel rules show ids, not tile labels: `E/📌️panels/🗿️artifact/🦀️.rs:135`.
- **m5.** Identical en and de labels for "Relation", "Slot", "Seed" and "Graph" (`graph/🦀️.rs:128,155,160`). "Seed" should be "Startwert" to match the German describe text.
- **m6.** Fill runs restart on every edit (`fill/🦀️.rs:310-311`, rebase and reconfigure both `Restart`), so dragging during a solve discards the run. Acceptable, but document it.

## 3. Not verifiable from the artifact alone

- Undo and redo (M1), pause, resume and step (M2), keyboard (M1), and selection-driven actions (M3).
- Accessibility of the React host (`🏢️semio-tech/🎡️play`) and the hub composition (`🌎️hub/🧩️compositions/🀄️wfc/🗃️apps/◻️2d`, wiring only).
- Recommended: verify these in the play app with `dev-wfc2d-react-prototype` before signing off.
