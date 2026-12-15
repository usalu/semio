# 🔲️ WFC grid2d Production-Readiness Audit (read-only)

Scope: `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d` (artifact), `✏️s/🔌️plugins/🀄️wfc/README.md`, hub composition `🌎️hub/🧩️compositions/🀄️wfc/🗃️apps/🔲️grid2d`.

Path shorthand used below:
- `S` = `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any`
- `E` = `S/✏️editor/🦀️.rs`, `G` = `S/✏️editor/🎭️modes/✏️edit/🪟️windows/🔲️grid/🦀️.rs`, `F` = `S/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣fill/🦀️.rs`, `P` = `S/✏️editor/📌️panels/🗿️artifact/🦀️.rs`, `X` = `S/🧬️schema/📸️snapshot/🔣️.json`

Not verified: the React/TypeScript host (framework-owned) was not read, so claims about palette rendering, keyboard shortcuts and selection consumers are inferred from Rust declarations only.

## 1. Editability (schema vs. mutation vs. UI)

Schema (`X`): `seed, width, height, cellWidth, cellHeight, periodicX, periodicY, tiles[{id,label,weight,media}], rules[{id,tileAId,tileBId,direction,allowed}], pinned[{x,y,tileId}], masked[{x,y}]`. There is no symmetry field.

| Field | Mutation | UI exposure | Status |
|---|---|---|---|
| seed | `change-seed` | generic command palette arg (`G` ~L120) | OK |
| width / height | `resize-grid` (cascades pins/masks) | palette arg | OK |
| cellWidth / cellHeight | `change-cell-size` | palette arg | OK |
| periodicX / periodicY | `change-periodicity` | palette toggles | OK |
| tile id | `create-tile` only | none after creation | GAP: cannot rename |
| tile label | `create-tile` only | none after creation | GAP: no `change-tile-label` |
| tile weight | `change-tile-weight` | palette arg | OK |
| tile media (bitmap/vector/image) | `change-tile-media` | raw JSON text field `mediaJson` (`G` L141) | GAP: no image picker, no colour picker, "recolor" means hand-written JSON |
| tile delete | `delete-tile` (cascades rules and pins) | palette | OK |
| rule create | `create-rule` | palette, free-text ids | OK |
| rule `allowed` / `direction` change | none | none | GAP: must delete and recreate |
| rule delete | `delete-rule` | palette | OK |
| pins set / clear | `pin-cell` / `unpin-cell` | canvas utility `pin` plus palette | OK |
| masks set / clear | `mask-cell` / `unmask-cell` | canvas utility `mask` | OK |
| symmetry | none (not in schema) | none | GAP (absent feature) |

Tree panel (`P` L132-134): read-only; tiles, rules, pins and masks are listed as rows with no per-row actions, so there is no in-tree delete or edit.

## 2. Interactivity

- Commands: 14 mutation commands plus view verbs are registered (`E` L876 via `G` `commands()`); edit mode declares `commands: Vec::new()` (`S/✏️editor/🎭️modes/✏️edit/🦀️.rs` L18). OK.
- Undo/redo: framework history with inverses for every mutation (`S/🧬️schema/🧬️mutations/*/↩️inverse/🦀️.rs`), tested by `history_edit_acceptance_law!` (`S/✏️editor/🧪️tests/🔬️unit/🦀️.rs` L465). Present.
- Keyboard shortcuts: none declared in grid2d (not verified in framework).
- Selection: tree is Single/Multiple selectable (`P` L~55) but no action consumes a selection to delete or edit.
- Fill tool: pause/resume/step/abort delegated to framework panel (`F` L111); cancel checked per step (`F` L515, L797). Present.

## 3. Features and stubs

- No `todo!`, `unimplemented!`, `TODO`, `FIXME` or `#[ignore]` in grid2d sources (grep on the artifact and wfc plugin; `#[ignore]` hits are only in 3d/grid3d/bitmap).
- Stale scaffold: `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🟦️.ts` L1 reads "SCAFFOLD ... not implemented".
- README promise "Clearing the example selection restores the initial example": the select (`G` `setActiveExample` arg) offers only pipes and terrain with no clear option. `example_document` (`E` ~L442) maps an empty id silently to pipes, so the path is unreachable from UI and the fallback is undocumented.
- README "author tiles and adjacency rules": possible only through the generic palette; there is no tile or rule editor.

## 4. Performance

- `G` L224-236 `cell_kind` linearly scans `masked` and `pinned` for every cell, and `G` L247-256 `layers_json` emits one layer per cell with no budget. Cost is O(w*h*(pins+masks)) per render. The preview has a budget (`S/✏️editor/🎭️modes/✏️edit/🪟️windows/👁️preview/🦀️.rs` L33) but the grid pane does not.
- `F` L444-458 `payload_from_commit` and L460-479 `payload_from_child` rebuild a full O(w*h) assignment vector per tick.
- `F` L576-599 `publish_tick` clones the 512-entry trace into the payload and re-encodes the whole payload per tick.
- `E` L231-233: `GRID2D_RETAINED_RAW_BYTES` and `GRID2D_ARTIFACT_MUTATION_MAXIMUM_BYTES` are both 1 MiB. Solve commits above this fail; `F` L607 surfaces it only as the opaque text `grid2d-fill-payload-capacity`.
- `E` ~L326: `ArtifactView::with_operation(input.snapshot, ...)` and 13 `.clone()` calls in `E`. Whole-document clone per edit is likely but not traced.
- No width/height upper bound in `X` (only `minimum: 1`) or in `resize-grid`.

## 5. i18n

- All labels found use `LocalizedLabel::native(en, de)` or `text(locale, en, de)`. No English-only label was found by grep (`G`, `P`, `F`, preview `S/.../👁️preview/🦀️.rs` L287).
- Preview surface name uses `surface_name(locale, "Preview", "Vorschau")`.
- Host (TS) strings were not checked.

## 6. Schema hardening

- `X` L63: `tiles[].media.child` is a remote `$ref` (`https://json.schemas.assets.semio-tech.com/...`), so validation of the document needs network access. This conflicts with the local-first rule.
- `X` `WfcTileMedia2d` (L~55-66) has no `additionalProperties: false` and no kind-conditional requirements (for example `bitmap` without `width`, `height`, `pixels` is accepted).

## Ranked gaps

### Blocker
1. **Example switch wipes the whole authored document, not undoable, no confirm.** `E` L555 with `reset_document_effect` (~L453); comment L119. Fix: route the swap through an undoable mutation or add a confirm step and journal the previous document.
2. **Cannot edit existing rules or tile labels.** No `update-rule` or `change-tile-label` mutation (`S/🧬️schema/🧬️mutations/`). Fix: add `change-rule` (allowed, direction) and `change-tile-label` mutations with inverses, schema, and palette args.

### Major
3. **No symmetry concept.** Absent from `X` and mutations. Fix: decide whether it is required; if so, add a schema field and a `set-symmetry` mutation.
4. **No per-row tree actions; no tile or rule editor UI.** `P` L132-134. Fix: add row actions (edit, delete) to the tree or a dedicated editor pane.
5. **Media edited as raw JSON.** `G` L141 `mediaJson`. Fix: typed image upload and colour picker fields mapping to `WfcTileMedia2d`.
6. **Solve capped at 1 MiB, no grid size bound.** `E` L231-233, `F` L607, `X` width/height. Fix: enforce a max grid size in the schema and `resize-grid`, and stream or chunk the commit.
7. **Remote `$ref` in snapshot schema.** `X` L63. Fix: vendor the child schema into the artifact tree and reference it locally.
8. **Per-tick full payload and trace clone during fill.** `F` L444-479, L576-599. Fix: emit deltas (changed cells only) and keep the trace in a ring buffer read by reference.
9. **Grid pane O(w*h*(p+m)) render.** `G` L224-236, L247-256. Fix: precompute a `HashSet` of pinned and masked coordinates and add a layer budget like the preview.

### Minor
10. **README example-clear promise unreachable; stale scaffold and loose media schema.** `E` ~L442 (`example_document`), `🏅️standards/🔖️1/🟦️.ts` L1, `X` L55-66. Fix: add an explicit clear option to the select, delete the scaffold file, and add `additionalProperties: false` plus kind-conditional `required` to `WfcTileMedia2d`.
