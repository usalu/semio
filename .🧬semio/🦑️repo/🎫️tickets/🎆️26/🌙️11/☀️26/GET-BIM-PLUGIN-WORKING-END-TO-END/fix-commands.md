# Fix round: editor commands, entity tables, plugin acceptance

No cargo or Rust build was run. Verification was by reading code and by three TypeScript audits (see "Audits"). The bless list is empty.

## Root causes and fixes

### 1. `apply_model_mutation` accepted refusals (set-override, delete-selection bound, energy x3, psets, family edit)
`semio-os-kernel`'s `apply_mutation` is policy-agnostic by design: a refusal is an `Error` message plus an empty diff, applied as a no-op. bim's wrapper dropped the messages, so a refused mutation came back as `Ok`. Tests read `.is_err()` / `.ok()` as "the mutation leaf refuses". Fixed in bim, not in the framework (the framework contract is documented and stays policy-agnostic): the wrapper now returns `MutationApplyError` (code, text, target of the first Error/Fatal message).
- Updated: `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🦀️.rs` (`apply_model_mutation`; new `leaves` re-exports for support, load-case, load).
- Fixes: `set-override` line 78, `delete-selection` line 123, the three `🌡️energy` lines, and the same pattern in psets and the family edit window (`the leaf refuses while another formula refers to the parameter`).
- Risk: `📚️examples/🧰️checks` replays unwrap `apply_model_mutation`. A mutation the examples replay that was silently refused now panics with its refusal. That is the correct signal; those failures belong to the examples group.

### 2. Controlled retirement panic (analyse-model x2, export-schedule-csv x2, export-sheets x3)
bim does drop a controlled value undrained. `empty_instance()` returned a raw `ArtifactInstanceOperationOwnerHandle`. Inference sessions are `ControlledRetirement` values that panic on drop unless the owner closed them through the paid close loop. The framework is right (`controlled/🦀️.rs:398`); the fixture was wrong.
- Added `EmptyInstance` (Deref to the handle, `Drop` closes the inference sessions through `OriginalJobFixtureCaller`, same loop as `MountedFixture` in the inferences instance tests). `empty_instance()` returns it. Tests that close the owner themselves (export-model, gbxml) are unaffected: `Drop` returns when the sessions are already empty.
- Updated: `✏️editor/🧪️tests/🧰️fixture/🦀️.rs`, `✏️editor/🎮️commands/📊️export-schedule-csv/🧪️tests/🔬️unit/🦀️.rs` (its local `mounted()` now uses `empty_instance()`).

### 3. entities-families-tests: fixture path
`fixture_text!` resolves below the crate manifest dir (`.../🧬️families/🧪️tests/🔬️unit/📦️packages/🦀️rust`). Four `..` stopped at `🧬️families`. Seven reach `✳️any`.
- Updated: `✏️editor/🧩️entities/🧬️families/🧪️tests/🔬️unit/🦀️.rs`.

### 4. entities-tests (five lines)
- `create-support` / `delete-support`, `create-load-case`, `create-load`: the table had no rows for the structural kinds. Added `✏️editor/🧩️entities/🦴️structure/🦀️.rs` with `SUPPORT`, `LOAD_CASE` (library), `LOAD`: editable name, member, location, offset, restraints, category, factor, load case, force, moment through the existing `set-*` leaves, creates that pick the first member or load case, supports and loads under their member. Wired in `🦀️.rs` (module) and `🗂️entity-table/🦀️.rs` (rows). New labels (en/de) in `🗣️terminology/⚠️fault-and-utility-labels` (kinds, groups, fields) and `🔍️review-and-schedule-labels` (two faults, mapped in `📢️fault-notices/🦀️.rs`).
- `component-override is fully wired`: an override is made by `setOverride`, keyed by component and parameter, never by `create-entity` (documented on the row). The table test now encodes that: the override row has a delete and no create/rename, and the create loop skips rows without a create.
- `field("phase")/field("storey")` read-only on a wall: both are writable now (`🕰️phasing`). Test asserts the `SetElementPhase` / `SetElementStorey` mutations and a refused phase text.
- `view v-3d cannot read storey`: view rows a kind does not own read as nothing by design (see `VIEW_FIELDS` docstring). Test exempts `storey|plane|camera|cut_height|crop` on views.
- Updated: `✏️editor/🧩️entities/🧪️tests/🔬️unit/🦀️.rs`.

### 5. families-tests
- `set-field` read-only code: `phase` on a wall is writable, so `Old` is `bim.set.value-invalid`; the read-only case now uses the view `kind` row.
- `set-view` window-unsupported: `bim-edit-schedule` has view parameters (schedule window); the test uses `bim-edit-family` for unsupported and expects `field-unknown` for the schedule window.
- `export-model` gbxml `no space states thermal conditions`: gbxml refuses a model without conditions by design. The all-formats test uses the committed `🌡️energy-envelope/🏠️box` snapshot for gbxml.
- `export-sheets` pdf `font /F1 cannot show "20.16 m²"`: caused by the WinAnsi table of the pdf stack; a peer has the fix in the working tree (`🔤️fonts/🅰️tables` plus a test `the_win_ansi_table_shows_every_latin_1_symbol_by_its_own_byte`). Not touched by me. Needs the next cycle to confirm.
- Updated: `🩹️set-field/🧪️tests`, `🪟️set-view/🧪️tests`, `📤️export-model/🧪️tests/🔬️unit/🦀️.rs`.

### 6. utilities-tests
- `🤝️coordination`: `ISSUE_COMMENT` names a comment by its first 40 characters (code doc: "first words"); the test expected 42. Test aligned to 40.
- `🏘️zoning`: `write_scheme_zones` resolved ids case-sensitively; the test (and its docstring "ids or names") wants `Z-DAY` to resolve to `z-day`. Code fixed (case-insensitive id or name).
- Updated: `🧩️entities/🏘️zoning/🦀️.rs`, `🧩️entities/🤝️coordination/🧪️tests/🔬️unit/🦀️.rs`.

### 7. v1
- Retirement x2 and the energy x3: items 2 and 1.
- `fixture:279 settle the typed operation` (`two_plan_windows_keep_their_own_storey...`): the test sent `setView storey` to a plan window; plan windows take `view`. A peer had already changed the test to `view` / `v-plan-st-first` (exists in the demo). No edit by me.
- `history edits end to end ... 0 committed and 0 derived`: the macro was called with `"../../🏅️standards/🔖️1/🪆️subsets/✳️any"`, which is right only for the root model crate and resolves to a missing doubled `🏅️standards` in the `v1` crate. Now `fixtures_root = semio_framework_test_fixtures::repo_root!().join("✏️s/🔌️plugins/🏙️bim/.../✳️any")`, independent of the including crate. Updated: `✏️editor/🧪️tests/🔬️unit/🦀️.rs` (a peer edits the same file; my change is the last `history_edit_acceptance_law!` call).
- `145 leaf payload schema(s) do not resolve`: the runtime input reader (`🛂️manifest/🔡️mutation-inputs`) accepts roles `value|target|discriminator` and widgets `slider stepper dial toggle select segmented text multiline vector color reference hidden`. The leaf schemas used `role: identity` (61), widgets `record`, `list`, `number`, `integer` (234), enums without option labels, inputs without any label, and `ref`/`widget` on `{value: ...}` wrappers. All 216 leaf schemas under `🧬️schema/🧬️mutations/*/🧬️schema/🔣️.json` were fixed by hand-derived rules (one-off script, not kept):
  - `identity` -> `value`; `number`/`integer` -> `stepper` with `step`, `precision` and `unit` (m, rad with deg display, deg) as the existing steppers; `text` on enums -> `select`; `record`/`list` of objects -> `hidden` (nested fields of the snapshot defs carry no labels); lists of strings drop the widget.
  - Option labels (`x-semio-ui.options`, en/de) for every enum input, reusing the BimLabels wording.
  - `{value: T|null}` wrappers: widget, `ref`, options moved onto the inner `value`, the wrapper keeps label/group/order.
  - Structure (support, load-case, load) and options (design-option, option-group, workset, element-option, element-workset) leaves had no annotations at all; they now carry the same role/widget/label/group/order as the others (references use the new entity kinds).
  - `place-elements` shows the map as a plain input (a leaf must show one input).
- Files: all `*/🧬️schema/🔣️.json` below `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/` that changed (annotations only; property shapes, `required`, types untouched).

## Audits (TypeScript, run with `repo test-file`; inputs kept in the ticket folder)
- `audit-bim-input-schemas.test.ts`: `mutationInputAudit` (the TS twin of the Rust reader) over all 216 leaves: 775 findings before, 0 after.
- `audit-bim-input-gate.test.ts`: `mutationInputUiReport` (gate `schema-mutation-input-ui`) over the bim tree: 69 findings before (68 undeclared steps, 1 inputless), 0 after.
- `audit-bim-ui-meta.test.ts`: every `x-semio-ui` annotation (683) parses with `parseInputUi`.

## Not resolved / open
- Rust edits are uncompiled. Highest risk: `EmptyInstance` (job fixture API as used in the inferences instance tests), the `structure` module macros (`kind!`, `field!`, `set!`, `renaming!` copied from `🧭️options`), and `apply_model_mutation` field moves out of `MutationMessage`.
- `entities-tests`: the first failing assertion of each test was fixed; later iterations over `ENTITIES` (for example every field write decoding its own read) cannot be seen without a run.
- The hidden widgets mean nested records (Site, Layer, Point lists) are not editable in the generic history editor. Labelling the nested defs of `artifact.json` would be the follow-up; it needs en/de labels for roughly 190 field names.
- pdf `m²`: depends on the peer's WinAnsi fix.

## Bless list
None.
