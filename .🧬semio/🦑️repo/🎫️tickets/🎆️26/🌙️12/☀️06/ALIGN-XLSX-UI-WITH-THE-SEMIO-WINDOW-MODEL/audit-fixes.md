# 🛠️ Audit Fixes: V7, V1, G3 and V9

Source: [xlsx-philosophy-audit.md](xlsx-philosophy-audit.md). Paths: `CONTRACT` = `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract`.

## 1. V7: raw-XML commands hidden from the palette (done)

- `CONTRACT/✏️editing/📨️action-bridge/🦀️.rs`: the `mutation` closure of `snapshot_edit_commands()` now ends in `.with_in_palette(false)`. The six commands (`setSnapshotValue`, `insertSnapshotValue`, `removeSnapshotValue`, `moveSnapshotValue`, `renameSnapshotKey`, `replaceSnapshotSource`) stay declared, so agents, tools, the Details window and the Source window still reach them.
- New language-agnostic fixture `CONTRACT/✏️editing/🧪️tests/🧫️fixtures/🪆️snapshot-edits/🔣️palette-visibility.json` (list of ids) and law `raw_snapshot_edit_commands_are_hidden_from_the_palette` in `CONTRACT/✏️editing/🧪️tests/🔬️unit/🦀️.rs`: the declared set equals the fixture and no command is palette-visible.
- No other fixture or law listed palette visibility for these commands (the artifact-acceptance fixture lists verbs, not palette rows).
- **Stale hub descriptors.** All 11 stdio hub component descriptors serialize `inPalette` per command, so every pair below is stale until regenerated (not run: heavy builds blocked by disk). Each pair is the `🔣️.json` plus `🛂️.descriptor.semio` in the same `🧩️component` folder:
  `🌎️hub/🧩️compositions/🗄️stdio/🧩️component` and `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/{📘️pdf,🛠️cad,🔤️text,🏠️bim,🧿️semio,💼️office,🎵️media,🔺️mesh,🖼️image,🔢️binary}/🧩️component`.
  The Details change below also adds the fault code `stdio.snapshot-edit.invalid-name` and its notice, which the same descriptors list (fault notices), so one regeneration covers both.

## 2. V1: `set-worksheet-pin` (left as is, with the reason)

- The option's measure (`xlsx-displayed-worksheet`, `📌️worksheet-pin/🎛️control.rs:36-60`) is a `WindowMeasure::Select`. Its only change hook is `on_change: ActionDescriptor { controller_id, action, args }`, so the combobox dispatches `set-worksheet-pin` today.
- The framework has no measure to window-config path. `WindowConfigOwner` mutations (`WindowConfigOwner::Mutation`) are written only through `Emit.window_config_mutations` returned by a job; a job runs only when an action, command or tool id routes to a registered factory. `WindowMeasure` has no config-binding variant. Every other window option in the framework follows the same shape: `world3d_projection_measures` builds `on_change` from an action id (`setProjection`, `setProjectionParam`), and the raster measures use commands.
- So the window action plus its retained factory is the mechanism by which the option writes its WindowConfig. Removing the declarations would leave the combobox with no dispatchable id, and re-declaring it as an app command would widen a one-window setting to app scope, which is worse for the model.
- It stays `in_palette(false)`, so users reach it only through the option combobox. The pin law ("worksheet pin on every build") is unchanged. A framework gap remains: a `WindowMeasure` variant bound directly to a `WindowConfigOwner` field, so that an option needs no action. That is a framework change and out of scope here.

## 3. G3 and V9: inline name input in the Details add gesture (done)

Choice: an inline input committing on Enter. A selectable set of schema names was rejected: `SnapshotDetailsProvider` has no allowed-child-names query for XML trees, so offering a set needs a new provider API plus per-format schema data.

- `CONTRACT/✏️editing/📨️action-bridge/🦀️.rs`: `insertSnapshotValue` (and the other value commands) understand three new `valueEncoding`s next to `json`: `xml-element-name` (typed name becomes an empty element), `xml-attribute-name` (typed name becomes an attribute with an empty value), `xml-text` (typed text becomes a text node). Names are trimmed and refused when empty, starting with a digit, `-` or `.`, or containing whitespace, control or markup characters (`< > & " ' = / ! ? [ ]`), with the code `stdio.snapshot-edit.invalid-name`. The three templates are built in one place, so no placeholder survives anywhere.
- `CONTRACT/✏️editing/🚨️fault-notices/🦀️.rs`: English and German notice for `stdio.snapshot-edit.invalid-name`.
- `CONTRACT/✏️editing/🪟️details/🏷️labels-and-controls/🦀️.rs`: new `insert_input` (text input, `commit: "enter"`, draft target keyed by path and encoding, bound to `insertSnapshotValue` on `Commit`). If the draft address is too long it falls back to the shared draft surface.
- `CONTRACT/✏️editing/🪟️details/🧱️xml-tree/🦀️.rs`: Add attribute, Add element and Add text are inputs, labelled with the existing localized labels ("Add attribute", "Add element", "Add text" and the German equivalents); "Add copy of" stays a button.
- Fixture law: `actionInputs` in `🔣️patch-cases.json` gained `typed-element-name`, `typed-attribute-name`, `typed-text`, and `namedInsertRejections` lists refused names; laws `direct_control_action_inputs_preserve_their_typed_values` (existing, now covering the new cases) and `typed_xml_names_reject_empty_spaced_and_markup_names`. The details window law `a_workbook_sheet_name_is_editable_and_a_sheet_can_be_inserted_and_removed` asserts the three inputs: empty value, Enter commit, `insertSnapshotValue` binding with the right encoding.
- Not exercised live: the input's draft clearing after a successful insert and the Enter commit in the browser. Both need the office rebuild.

## 4. Results

Exact `test result` lines (one cargo job at a time, `MIN_DISK_GIB=12`, scripts `audit-fixes-run1.sh`, `audit-fixes-run2.sh`, `audit-fixes-run3.sh`):

| Run | Result |
| --- | --- |
| `semio-s-artifact-stdio-contract-editing` lib | `test result: ok. 34 passed; 0 failed` (first run: 1 failed, my new fixture compared object key order that the fixture parser sorts; fixed in the test only, re-run green) |
| `semio-s-artifact-stdio-contract-editing-details` lib | `test result: ok. 39 passed; 0 failed` |
| `semio-s-artifact-stdio-contract` `details_arena_headroom` | `test result: ok. 1 passed; 0 failed` |
| `semio-s-artifact-stdio-contract` `details_node_budget` | `test result: ok. 2 passed; 0 failed` |
| `semio-s-artifact-stdio-contract` `table_arena_headroom` | `test result: ok. 3 passed; 0 failed` |
| `semio-s-artifact-stdio-xlsx-base` lib | `test result: ok. 24 passed; 0 failed` |
| `semio-s-artifact-stdio-xlsx-base` `editor_laws` | `test result: ok. 45 passed; 0 failed` |
| `semio-s-artifact-stdio-xlsx-strict` lib | `test result: ok. 29 passed; 0 failed` |
| `semio-s-artifact-stdio-xlsx-transitional` lib | `test result: ok. 43 passed; 0 failed` |
| `semio-s-artifact-stdio-xlsx` `edit_rules_laws` | `test result: ok. 13 passed; 0 failed` |
| `semio-s-artifact-stdio-xlsx` `clipboard_laws` | `test result: ok. 25 passed; 0 failed` |

Rebuild: all production Rust edits (`action-bridge`, `fault-notices`, details `🦀️.rs`, `labels-and-controls`, `xml-tree`) predate the office rebuild that began at 17:04:25 (`🗑️generated/pane/build9.start`); the later edits were test files only. No further rebuild is needed.
