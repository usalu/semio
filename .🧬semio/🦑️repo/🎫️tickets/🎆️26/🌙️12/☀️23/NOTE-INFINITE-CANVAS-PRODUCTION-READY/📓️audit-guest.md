# 📓 Audit: Rust note plugin (guest, read-only)

Scope: `✏️s/🔌️plugins/🗒️note` in `/Users/ueli/Documents/semio`. No source edits, no builds, no git-modifying commands. Only this file was written.

Path shorthands used below (all relative to the plugin root unless stated):

- `P` = `✏️s/🔌️plugins/🗒️note`
- `A` = `P/🗿️artifacts/🗒️note` (artifact crate root; `A/🦀️.rs` is the facade)
- `ANY` = `A/🏅️standards/🔖️1/🪆️subsets/✳️any` (the `any` subset that owns `NoteBlockNode`)
- `BLK` = `A/🏅️standards/🔖️1/🪆️subsets/🧱️block` (block subset with the mutation leaves)
- `ED` = `ANY/✏️editor` (editor: commands, panels, windows, manifest)

Line numbers were read with grep/sed at audit time. Anything marked "not verified" was not settled by reading.

---

## 1. `NoteBlockNode`: definition and every site that must change for a new variant

### 1.1 Definition

- Enum: `ANY/🧬️schema/🦀️.rs:526-638` (`pub enum NoteBlockNode`, 6 variants: `Text`, `Image`, `Table`, `Math`, `Ink` (wire kind `stroke`), `Group`).
- Shared fields on every variant: `id, name, x, y, width, height, rotation (default 0), visible (default true), locked (default false)`.
- Re-export: `A/🦀️.rs:83`.
- Discriminant helpers in `ANY/🧬️schema/🦀️.rs`: `block_id` 162, `block_name` 168, `block_kind` 174-182 (`Ink` -> `"stroke"`, `Group` -> `"group"`), `block_visible` 185, `block_locked` 191, `block_tree_row_id` 208, `find_block` 216, `find_block_location` 233, `container_len` 251, `flatten_blocks` 261, `create_block_by_kind` 275-300 (kind strings `image`, `table`, `math`, `stroke`, `group`, default arm = text), `block_bounds` and `block_transform` live in `ANY/🚪️io/🦀️.rs:56-78`.

### 1.2 Schema facets (hand-written leaves, all must change)

| Facet | File | Lines |
|---|---|---|
| JSON Schema | `ANY/🧬️schema/🔣️.json` | 36 (`$ref`), 148 (`NoteBlockNode` def), 509 (`$ref`) |
| GraphQL | `ANY/🧬️schema/🔗️.graphql` | 7 (`blocks`), 19 (interface), 20-25 (six `implements` types) |
| Protobuf | `ANY/🧬️schema/🛰️.proto` | 9 (repeated field), 21 (`oneof kind`), 22-27 (six messages) |
| TypeScript | `ANY/🧬️schema/🟦️.ts` | 38-45 (union), 104-118 (`parseNoteBlockNode`, comment says "six") |
| Rust (schema) | `ANY/🧬️schema/🦀️.rs` | 526-638 (enum), 162-300 (helpers + factory) |
| Descriptor | `ANY/🧬️schema/📇️descriptor/🦀️.rs` | `include_str!` of the leaves; picks up file content, does not list variants (not verified whether it needs a registry entry for a new facet) |
| Snapshot facet | `ANY/🧬️schema/📸️snapshot/{🦀️.rs,🟦️.ts,🔗️.graphql,🔣️.json,🛰️.proto}` | Same six-variant shape; the `🦀️.rs` and `🟦️.ts` copies were matched by the appendix grep (section 6) |
| Diff facet | `ANY/🧬️schema/🔺️diff/{🦀️.rs,🟦️.ts,🔗️.graphql,🔣️.json,🛰️.proto}` | `NoteBlockPatch` (fields for width/height/font size/stroke width) lives here; a new variant needing new patch fields must add them |
| Mutation facet | `ANY/🧬️schema/🧬️mutations/{🟦️.ts,🔣️.json}` | `🟦️.ts:241` union member; `🔣️.json:76` `$ref` for resize-block. `🛰️.proto` and `🔗️.graphql` describe the `NoteMutation` document shape only and do not enumerate mutation kinds (not verified beyond grep) |
| Mutation union | `ANY/🧬️schema/🧬️mutations/🦀️.rs` | 34 variants in `NoteMutation` (lines ~24-57), `KINDS` list (~138-174, 34 entries), re-exports (~82-120), builders (~354-356) |

The JSON Schema `NoteBlockNode` def at `🔣️.json:148` is the one that carries `"const"` kind values (`stroke` at 392, `group` at 477). Any new variant needs a new `const` branch there.

### 1.3 Codecs (each has its own match or tag table)

| Codec | File | Sites |
|---|---|---|
| Text DSL (derived) | `ANY/🚪️io/📝️text/📸️snapshot/🦀️.rs` | No explicit match; parse/print come from the derived `ArtifactDsl`. Grammar file is hand-written and STALE, see 1.4 |
| Text grammar | `ANY/🚪️io/📝️text/📸️snapshot/📖️.grammar.semio:13-17` | Lists `text`, `image`, `shape` only. Used only by `🧪️tests/🔬️semio-grammar-conformance` (not verified whether it checks the full variant set) |
| Text mutations | `ANY/🚪️io/📝️text/🧬️mutations/🦀️.rs` | Re-exports `resize_block` at 56; mutation grammar `📖️mutations.grammar.semio` |
| Binary snapshot | `ANY/🚪️io/💾️binary/📸️snapshot/🦀️.rs` | Matches at 30-35 (common fields), 79-105 (row budget per variant), 194-205 (encode) and 284-330 (decode by kind tag). Not fully read |
| SQLite snapshot (Rust) | `ANY/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs` | `kind()` line 39 (`Ink` -> `"ink"`), 79-105 (budget), 194-205 (encode), 284-330 (decode: `"text"`, `"image"`, `"table"`, `"math"`, `"ink"`, `"group"`, default `invalid`), 352, 399-435 (tests) |
| SQLite snapshot (TS) | `ANY/🚪️io/🪶️sqlite/📸️snapshot/🟦️.ts` | 66-95 (insert, `stroke` -> DB `"ink"` at 72, switch 89-95), 193-205 (load), 233-240 (decode `case "ink"` -> `kind: "stroke"`, `case "group"`) |
| Binary/Text tests | `ANY/🚪️io/📝️text/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs:31-93`; `ANY/🚪️io/💾️binary/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs:6,35,50` | Literal construction of each variant |
| Export DXF r12 | `ANY/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📐️dxf/🔖️r12/✳️any/🦀️.rs:8,26` | `if let` on Ink/Text |
| Export PDF 1.4 | `ANY/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📖️pdf/🔖️1.4/🧱️pdf-page-text/🦀️.rs:5,29` | Text only |
| Import SVG 1.1 | `ANY/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🦀️.rs:8,29` | Lossy stub, one text block |
| Import DXF r12 | `ANY/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📐️dxf/🔖️r12/✳️any/🦀️.rs:7,34` | Ink/Text creation |
| Import PNG 1.2 | `ANY/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📷️png/🔖️1.2/✳️any/🦀️.rs:9,55` | Image block |
| Import PDF 1.4 | `ANY/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📖️pdf/🔖️1.4/🧱️pdf-page-text/🦀️.rs:5,32` | Text block |
| SVG/DXF/PDF renderer | `ANY/🚪️io/🦀️.rs:56-61` (bounds), 71-78 (transform), 145-175 (draw per variant; Table/Math/Group share a fallback arm at 170) | Rendering |
| Ink events | `ANY/✏️editor/🎮️commands/🖊️ink-apply-events/🦀️.rs:248-290` (`ink_block_from_points`, `text_block_from_dwg`) | Constructs Ink and Text |

Other codecs listed in the repo layout (`🔁️codec` in `ANY/🏭️generator`) build fixtures, not blocks. Not verified beyond grep.

### 1.4 Stale or drift items to fix alongside a new variant

- `ANY/🚪️io/📝️text/📸️snapshot/📖️.grammar.semio:13-17` still says `text | image | shape`. It predates the six variants.
- `ANY/🧬️schema/🧬️mutations/🦀️.rs:5-15` doc comment says "21 block mutations", while the enum and `KINDS` both have 34 entries (9 document scalars + 3 asset + 22 block-tree). Doc drift.
- `ANY/🧬️schema/🧬️mutations/🦀️.rs:1-15` and `A/🦀️.rs:2` describe the block family in prose; update when counts change.
- Wire kind naming differs per codec: `stroke` (schema, TS, JSON, GraphQL, proto) versus `ink` (SQLite row kind, `ANY/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:39`, `🟦️.ts:72`). Consistent mapping, but a new variant needs its own mapping in each codec.

### 1.5 Fixtures, oracles, tests and harness that encode the variant set

- Editor example: `ED/📚️examples/🎬️demo-session/🦀️.rs:69,95` (uses `is_kind(entries, "group")`), `ED/📚️examples/🎬️demo-session/🖼️assets/🎮️.cmd.semio:7-8`.
- Demo document: `ANY/🖼️assets/🎬️demo/🗣️.dsl.semio` (parsed by `ANY/🚪️io/📝️text/📸️snapshot/🦀️.rs:12`). Not read.
- Cohort fixture: `ANY/🧪️tests/🧫️fixtures/🔣️.json` (mutation fixtures, `resize-block` at 772-815; no `NoteBlockNode` token but carries kind tags; not fully inspected).
- Mutation harness: `BLK/🧪️tests/🧱️mutate-note-1-block/{🥒️.feature:46,73; 🐍️.py:63,144,146,215,294; 🦀️.rs:25}`. The same `🐍️.py` (lines 215, 294) is copied into `ANY/🧪️tests/📜️mutate-note-1-a5bb7f/🐍️.py` and into the text, table, asset, canvas, math, document, ink subsets.
- Oracle: `ANY/🔮️oracles/🔣️.json:72` (prose only). Per-block oracle: `BLK/🔮️oracles/🔣️.json` (lines 26, 163-165, 432-443, 933, 976, all `resize-block`).
- Tests: `ANY/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs:169,283-285`; `ANY/🧬️schema/🧪️tests/🔬️unit/🦀️.rs`; `ANY/🧬️schema/📸️snapshot/🧪️tests/🔬️round-trip/🦀️.rs`; `ANY/🧬️schema/🧪️tests/🪪️document/🟦️.ts:24-25`; `ANY/🚪️io/🧪️tests/🔬️media/🦀️.rs:1-155`; `ANY/🚪️io/🧪️tests/🔬️pdf-page-contract/🦀️.rs:1,46`; `ANY/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts:53-103`; `ANY/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:399-435` (depth tests).
- Generator: `ANY/🏭️generator/📜️script.ts` (`RECIPES` at lines ~50-70, mirrors `🔁️codec/🧫️recipes/🦀️.rs`). Generator CLI: `ANY/🏭️generator/🔁️codec/⌨️cli/🦀️.rs`.
- Descriptor and package mirrors (`📦️packages/🦀️rust/🪞️mirror/🦀️.rs`) carry `pub mod` trees per variant; the descriptor list must match if a new mutation kind is added.

### 1.6 Complete grep of `NoteBlockNode` (every match, path:line)

Generated at audit time with `grep -rn NoteBlockNode P --exclude-dir=target -I` (424 lines). Appended below section 6.

---

## 2. Recipe: add ONE mutation leaf (model: `resize-block`, block subset)

`resize-block` is the leaf `BLK/🧬️schema/🧬️mutations/↔️resize-block/`. It is a single-field-group payload (`id`, `new_width`, `new_height`).

### 2.1 Leaf directory (create the same shape)

- `↔️resize-block/🦀️.rs`: payload struct `ResizeBlock` with `#[dsl(keyword = "resize-block")]`, `#[mutation_leaf(contract = ::protocol)]`, serde camelCase; builder `resize_block<Op>(...)`; `impl MutationKind` (`SEMANTICS = {verb, entity, kind, record}`, `label()` en/de, `target()`); `impl ColdMutationKind` (`diff` -> `super::diff::diff`, `inverse` -> `super::inverse::inverse`).
- `↔️resize-block/🔣️.json`: leaf metadata: `semanticKind`, `displayName`, `emoji`, `aggregateVariant` (`ResizeBlock`), `payloadSchema` (`🧬️schema/🔣️.json`), `textOpcode`, `binaryTag` (null), `invertibility` (`explicit-mutation`), `diffParticipation` (`detect`), `outcomeClasses`, `composition` (`atomic`), `requiredLanguageSurfaces` (`rust`, `json-schema`).
- `↔️resize-block/🧬️schema/🔣️.json`: payload JSON Schema.
- `↔️resize-block/🔺️diff/🦀️.rs`: validation (`target-missing`, `invariant` for non-finite or non-positive, warning `no-op`), then `NoteDiff::block_patches`.
- `↔️resize-block/↩️inverse/🦀️.rs`: inverse step.
- `↔️resize-block/🧪️tests/📐️enlarges/🦀️.rs`: leaf test.
- Fixtures: `BLK/🧪️tests/🧫️fixtures/🧬️mutations/↔️resize-block/📐️enlarges/{🦠️mutation,🎯️outcome,🔺️diff,📸️snapshot/⬅️before,📸️snapshot/➡️after}/🔣️.json`.
- Package mirror: the `📍️move-block/📦️packages/🦀️rust/🦀️.rs:42` tree shows the generated `pub mod resize_block` layout. Whether a tool regenerates it was not verified.

### 2.2 Registrations and generated or aggregate outputs

1. Subset registry text: the subset description lists the block mutation names at `A/🏅️standards/🔖️1/🪆️subsets/🔣️.json:21`. Update the prose.
2. Aggregate enum: `ANY/🧬️schema/🧬️mutations/🦀️.rs` add variant (`ResizeBlock(ResizeBlock)` at line 52), `pub use` (line 82), `KINDS` entry (line 147), builder fn (354-356).
3. Schema facets: `ANY/🧬️schema/🧬️mutations/🔣️.json` (add `$ref`, around 76), `🟦️.ts` (interface ~148-149 and union ~241 as `{ mutation: "resizeBlock" }`).
4. Artifact facade: `A/🦀️.rs:377-380` (`pub mod resize_block { pub use ...::resize_block::*; diff; inverse; }`).
5. Text codec: `ANY/🚪️io/📝️text/🧬️mutations/🦀️.rs:56` (import), `📖️mutations.grammar.semio` (opcode). Binary: none (`binaryTag: null`).
6. Apply: `ANY/🚪️io/🦀️.rs` dispatches through `dsl::Mutations` derive. No per-variant code (not verified beyond reading `🚪️io/🦀️.rs` header).
7. Oracles and evidence: `BLK/🔮️oracles/🔣️.json` (mutation catalog at 26, testEvidence 163-165, 432-443 `operation`/`variant`, 933, 976). Subset-level `ANY/🧪️tests/🧫️fixtures/🔣️.json:772-815`.
8. Generator: `ANY/🏭️generator/📜️script.ts:63` (TS RECIPES entry, must match Rust), `ANY/🏭️generator/🔁️codec/🧫️recipes/🦀️.rs:180` (Rust recipe), SVG carriers `BLK/🧪️tests/🧫️fixtures/↔️resizes-the-image-block/{⬅️before.svg,➡️after.svg}`.
9. Python harness KINDS and branches: `BLK/🧪️tests/🧱️mutate-note-1-block/🐍️.py:215,294`, `🥒️.feature:46,73` (scenario table), `🦀️.rs:25` (KINDS array). Same branches in the other eight `mutate-note-1-*` subsets.
10. Unit tests: `ANY/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs:169,283-285`; kinds catalog `ANY/🧬️schema/🧬️mutations/🧪️tests/🔬️kinds-catalog/📦️packages/🦀️rust/🦀️.rs:90`.
11. Consumers: `ED/🩹️patch-blocks/🦀️.rs:6,47-48` (inspector "width"/"height"), `ED/🎮️commands/🖊️ink-apply-events/🦀️.rs:14,68` (gesture diff).
12. Descriptor: `ANY/🧬️schema/📇️descriptor/🦀️.rs` (no edit needed if facets unchanged; verify).

### 2.3 Observed gap for the wider goal

`resize-block` has no dedicated editor command. It is reached only through `patch-blocks` (field `width`/`height`) and the ink gesture diff. A new user-facing resize-like command must add a `ED/🎮️commands/<name>/` leaf and registrations from section 3.

---

## 3. Recipe: add ONE editor command (model: `add-block`)

`add-block` is `ED/🎮️commands/➕️add-block/🦀️.rs`. Payload `AddBlock { kind: String, x: f64, y: f64 }` with `#[dsl(keyword = "add-block")]`. `handle` calls `schema::create_block_by_kind` and emits `schema::mutations::create_block(block, None, None)`.

Files and registrations, in order:

1. Command module: `ED/🎮️commands/➕️add-block/🦀️.rs` (struct, `handle`).
2. Command tests: `ED/🎮️commands/➕️add-block/🧪️tests/🔬️unit/🦀️.rs` (dispatch, undo/redo round-trip at 33-36, unknown-kind case at 42).
3. Command enum (Rust decode table): `ED/🎼️command-enum/🦀️.rs:4` (import), `:35` (`"addBlock" as "add-block" => add_block::AddBlock`), `:194-198` (`"addBlock" =>` decode with `only(entries, &["kind","x","y"])`), `:262` (unsupported fallback).
4. Module wiring: `A/🦀️.rs:534-535` (`pub mod commands { pub use ...::commands::add_block; }` via the kinds-catalog crate), `ED/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/🦀️.rs:46-52` (mirror), `ANY/🧬️schema/🧬️mutations/🧪️tests/🔬️kinds-catalog/📦️packages/🦀️rust/🦀️.rs:122-124`.
5. Manifest (`ED/🦀️.rs`):
   - `:135` tool execution contract (`"addBlock" => resumable(65_536, 4_096, 1, 262_144, 7_500, 1, 1)`).
   - `:380` `mutation_command("addBlock", "Add Block" / "Block hinzufügen", "document")`.
   - `:411-422` `command_args("addBlock", ...)` with `kind` options text, image, table, math, stroke (`Ink`), group. Labels are inline, not from `🗣️terminology`.
   - `:468-469` `action_describe` and `action_use_when` (en only in the code; German label for describe at 468).
   - `:517` `action_interactive_job(..., Migrated)`.
6. Publication: `ED/🧵️retained/🦀️.rs:32` (tool list), `:68` (`ArtifactToolPublicationContract { tool_id: "addBlock", lanes: [Artifact] }`).
7. Canvas path (separate): `ED/🎮️commands/🖊️ink-apply-events/🦀️.rs:31-32,118` (`NoteCanvasEvent::AddBlock { block, parent_id, index }`).
8. Palette and panel: `ED/📌️panels/🗿️artifact/🦀️.rs:63-67` (block tree only, no add row). Test `ED/📌️panels/🗿️artifact/🧪️tests/🔬️unit/🦀️.rs:37` asserts "Add Text", "Add Table" etc. are absent.
9. Behavioural mutation: `BLK/🧬️schema/🧬️mutations/➕️create-block/🦀️.rs` (leaf), aggregate `ANY/🧬️schema/🧬️mutations/🦀️.rs` (`CreateBlock` variant).
10. Kind factory: `ANY/🧬️schema/🦀️.rs:275-300`.
11. Cohort and examples: `P/🧪️tests/🧫️fixtures/🧪️action-cohort/🔣️.json:15,56`, `P/🧪️tests/🧭️action-cohort/🟦️.ts`, `ED/📚️examples/🎬️demo-session/🖼️assets/🎮️.cmd.semio:7-8`.
12. Inline unit tests inside `ED/🧪️tests/🔬️unit/🦀️.rs:311,401-406,706,718`.
13. Shared run context used: `ED/🎯️dispatch-ctx/🦀️.rs:13` (`id_owner`).

---

## 4. Absent, stubbed or broken user-visible features

### 4.1 Absent (requested goal items and beyond)

- Z-order (bring/send): no mutation, no command, no key binding. Order is array order only (`ANY/🧬️schema/🦀️.rs` `NoteBlockNode`, `🔣️.json:21` prose "z-order-meaningful").
- Group and ungroup: no command. Only empty group creation via `add-block kind=group`. Nesting exists only through `move-block-to-container` (`BLK/🧬️schema/🧬️mutations/🚚️move-block-to-container/`) and `drag-blocks`. A UI path for nesting was not verified.
- Align and distribute: none.
- Rotate: `rotation` field exists on all six variants and is honored in rendering (`ANY/🚪️io/🦀️.rs:71-78`), but no mutation or command sets it. Mutation KINDS list has no rotate.
- Style: no mutation for Text font weight or alignment (`font_weight`, `align` fields exist, no setter), no mutation for stroke colour (`Ink.color` fixed to `[0,0,0,1]` at creation, `ANY/🧬️schema/🦀️.rs:296`), no fill or stroke for Text, Table, Math, Group (rendered in fixed grey at `ANY/🚪️io/🦀️.rs:170-172`).
- Image upload: no command creates an asset. `create-asset` and `replace-asset-payload` exist only as mutations in the asset subset (`A/🏅️standards/🔖️1/🪆️subsets/🖼️asset/🧬️schema/🧬️mutations/`), not as editor commands. Image blocks created by `add-block kind=image` use `image_key: "placeholder"` and render as a grey outline.
- Copy and paste, select-all as a command: none (see 4.2).
- Zoom to fit, zoom presets: only `setCameraZoom` with a raw number.
- Export to SVG, PDF, DXF, PNG from the editor: only `saveDownload` (`ED/🎮️commands/💾️save-download/🦀️.rs`) emits the DSL text file `🗒️semio.note.dsl`. The exporters exist under `ANY/🚪️io/📤️export/` but no editor command or utility reaches them (grep of `ED` for dxf/pdf/svg/png: no matches).

### 4.2 Stubbed

- Navigator Enter: `ED/🎭️modes/✏️edit/🪟️windows/🧭️navigator/🦀️.rs:53-60` sets `on_submit: note_action("selectAll")`, but no `selectAll` command exists in `ED/🎼️command-enum/🦀️.rs` or the manifest. Placeholder text "Select all" is shown for an input whose submit dispatches an unknown action.
- `navigatorEngagementInput`: `ED/🎮️commands/🧭️navigator-engagement-input/🦀️.rs` returns `Emit::default()` (no-op).
- `engagementInput` and `engagementSubmit`: `ED/🎮️commands/💬️engagement-input` stores text in transient state; `engagement-submit` renames only when exactly one block is selected (see 5.3).
- SVG import: `ANY/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🦀️.rs:1-4` documents the stub. It dumps the raw XML into one text block with `IoFidelity::Lossy`.
- PNG import: `…/📷️png/🔖️1.2/✳️any/🦀️.rs:1-4` wraps the whole PNG as one image block, `IoFidelity::Lossy`.
- Empty placeholder folders, no implementation: `ED/📌️panels/.../🪛️utilities/📌️.empty.md`, `ED/🎭️modes/✏️edit/🪟️windows/*/🪛️utilities/`, `ED/🎭️modes/✏️edit/🎮️commands/📌️.empty.md`, `ED/🫧️transient/📌️.empty.md`, `P/🎮️commands/📌️.empty.md`.
- Examples: `setActiveExample` accepts only `""` (empty) and the demo id (`ED/🎮️commands/🗃️set-active-example/🦀️.rs`). Only one example is declared (`ED/📚️examples/🎬️demo-session`).

### 4.3 Panels and options

- Panels: `inspection` is a read-only summary (schema, block count, active utility, snap status) `ED/📌️panels/🔍️inspection/🦀️.rs`. `catalogue` is a read-only list of six labels (`ED/📌️panels/🛍️catalogue/🦀️.rs:24-46`, includes "group" but no utility creates a group). `artifact` shows the block tree only (`🗿️artifact/🦀️.rs:63-67`).
- Inspector field editing relies on the `patchBlocks` command (`ED/🩹️patch-blocks/🦀️.rs`). Whether any UI calls it was not verified (the React shell is outside `P`).
- Composite window options: pencil, camera, grid, snap, eraser-point, eraser-stroke (`ED/🎭️modes/✏️edit/🪟️windows/🖼️composite/☑️options/`). Navigator options: zoom, grid-visible.
- Utilities (`ED/🎭️modes/...composite/🦀️.rs` and `ED/🦀️.rs:541-553`): selectDirect, selectMarquee, text, image, table, math, pencil, eraserStroke, eraserPoint, pan. No utility for group or for stroke-only drawing beyond pencil. `eraserStroke` and `eraserPoint` both use icon `eraser` (cosmetic).
- Key bindings (`ED/🦀️.rs:557-574`): undo, redo (two bindings), delete and backspace, mod+d duplicate, arrow nudge (1 px) and shift nudge (10 px). No binding for group, z-order, rotate, copy, paste or select-all. `mod+d` may conflict with the browser bookmark shortcut (not verified in the host).
- Grid spacing and snap spacing have different floors: `set-grid-spacing` clamps to min 4 (`ED/🎮️commands/📏️set-grid-spacing/🦀️.rs`), `set-snap-grid-spacing` to min 1. No maximum on either.

---

## 5. Suspected bugs (code reading; not reproduced at runtime)

### 5.1 `move-block` drop position ignores the target block

File: `ED/🎮️commands/🚚️move-block/🦀️.rs`.

- `drop_position == "before"` always gives `index = 0`. Parent is only set when the target is a `Group`, otherwise `None` (root).
- Any other drop position gives `index = document.blocks.len()`, which is the end of the root.
- Input: blocks `[A, B, C]`, move `A`, target row for `C`, drop `before`. Expected `[B, A, C]`. Code computes `index 0`, which leaves `[A, B, C]` (no-op). Wrong.
- Input: same blocks, move `A`, target row for `B`, drop `after`. Expected `[B, A, C]`. Code computes root end, clamped to `[B, C, A]`. Wrong.
- Input: target is a child inside a group. Parent becomes `None`, so the block leaves the group and goes to the root. Expected: insert beside the child in its group. Not runtime-verified (depends on `block_id_from_tree_row_id`).

### 5.2 Numeric patch fields skip validation

- `ED/🩹️patch-blocks/🦀️.rs:21-29` parses `number()` with `str::parse::<f64>`, which accepts `NaN`, `inf` and negative values.
- `textSize` routes to `change-block-font-size`. Its diff (`BLK/🧬️schema/🧬️mutations/🔤️change-block-font-size/🔺️diff/🦀️.rs`) has no finite or positive check. Input: `patchBlocks ids=[t1] field=textSize value=-5` writes font size `-5`.
- `inkWidth` routes to `change-block-ink-width` (`ANY/🧬️schema/🧬️mutations/🖊️change-block-ink-width/🔺️diff/🦀️.rs`), also no check. Input `value=0` or `NaN` is accepted.
- Contrast: `resize-block` and `change-pencil-width` both reject non-finite and non-positive values. So this is an inconsistency, not a missing pattern.

### 5.3 Engagement submit silently discards input

File: `ED/🎮️commands/📤️engagement-submit/🦀️.rs`.

- The rename runs only if `selected_block_ids.len() == 1`. The transient input is cleared unconditionally afterwards.
- Input: select two blocks, type "Hero" in the navigator input, press Enter. Result: nothing renamed, input cleared, no fault or notice.

### 5.4 Silent failure and non-undoable replacement

- `ED/🎮️commands/📄️load-document-json/🦀️.rs`: invalid JSON or wrong schema returns `Emit::default()` (no fault, no notice). Input `json="{oops"` does nothing and tells the user nothing.
- `load-document-json` and `set-active-example` replace the whole document through `Effect::LoadDocument` (`ED/🧰️support/🦀️.rs:18-22`), which the code comments say is outside undo history. Both actions are declared destructive (`ED/🦀️.rs:492-496`). Whether the host asks for confirmation was not verified.

### 5.5 Navigator submit dispatches an unknown action

- `ED/🎭️modes/✏️edit/🪟️windows/🧭️navigator/🦀️.rs:59-60` dispatches `selectAll`. No such command is registered (grep of `ED` for select-all: no match). Expect a fault from `ED/🎼️command-enum/🦀️.rs:262`. Not runtime-verified.

### 5.6 `add-block` silently falls back to text

- `ANY/🧬️schema/🦀️.rs:275-300`: any unknown `kind` (match default arm) creates a Text block. Input: `addBlock kind=chart x=0 y=0` yields a text block, no fault. The UI option list constrains this, but DSL or direct calls do not.
- `image` placeholder key `"placeholder"` (`ANY/🧬️schema/🦀️.rs:278`) is not an asset. If an asset with this key ever exists, every placeholder image would show it.

### 5.7 Block id collision risk (multi-user)

- `ANY/🧬️schema/🦀️.rs:135-137`: `NoteIdOwner::for_document_child` seeds the serial from the top-level block count, and scope = `document.id + command id`. `allocate` returns `prefix-<scope-hash>-<serial>`.
- Two replicas of the same document that each add a block of the same kind at the same top-level count produce the same id. For a multi-user system (CLAUDE.md requires it) this is a merge collision. Not verified at runtime.

### 5.8 Grammar and doc drift

- `ANY/🚪️io/📝️text/📸️snapshot/📖️.grammar.semio:13-17` lists `text | image | shape` (see 1.4).
- `ANY/🧬️schema/🧬️mutations/🦀️.rs:5-15` says 21 block mutations; the enum has 34 variants total (22 block-tree). Doc drift.

### 5.9 Smaller items

- `A/🦀️.rs:537-541` re-exports commands from crates named `…tests_hides_the_grid…` (`semio_s_artifact_note_note_tests_hides_the_grid::editor::note::commands::{delete_selection, duplicate_block, duplicate_selection, engagement_input, engagement_submit}`). A production facade pointing at a test-named crate looks wrong. Whether this is generated was not verified.
- `ED/🎮️commands/💾️save-download/🦀️.rs` names the export file `🗒️semio.note.dsl`. The name contains an emoji and a variation selector, which some hosts and filesystems may mangle. Not verified.

---

## 6. Appendix: full `NoteBlockNode` grep

Command: `grep -rn NoteBlockNode P --exclude-dir=target -I` (run from the plugin root, paths printed relative to it).

```text
🗿️artifacts/🗒️note/🦀️.rs:83:pub use semio_s_artifact_note_note_schema::{NOTE_DOCUMENT_SCHEMA, NoteBlockNode, NoteCamera, NoteImageAsset, NoteTableCell, NoteTextChild, NoteTextParagraph, NoteTextRun, default_true, default_zoom, note_block_text, note_text_child_handle, note_text_child_record, paragraphs_from_text_snapshot, text_snapshot_from_paragraphs};
🗿️artifacts/🗒️note/🔨️modules/🧩️widgets/🦀️.rs:6:use crate::{NoteBlockNode, NoteImageAsset, NoteSnapshot};
🗿️artifacts/🗒️note/🔨️modules/🧩️widgets/🦀️.rs:115:    pub block: &'a NoteBlockNode,
🗿️artifacts/🗒️note/🔨️modules/🧩️widgets/🦀️.rs:177:    pub block: NoteBlockNode,
🗿️artifacts/🗒️note/🔨️modules/🧩️widgets/🦀️.rs:182:    pub fn block(block: NoteBlockNode) -> Self {
🗿️artifacts/🗒️note/🔨️modules/🧩️widgets/🦀️.rs:218:    pub blocks: Vec<NoteBlockNode>,
🗿️artifacts/🗒️note/🔨️modules/🧩️widgets/🦀️.rs:250:    fn create(&self, ctx: &mut NoteWidgetCreateContext<'_>) -> NoteBlockNode;
🗿️artifacts/🗒️note/🔨️modules/🧩️widgets/🦀️.rs:253:    fn validate(&self, _block: &NoteBlockNode) -> Result<(), NoteWidgetIssue> {
🗿️artifacts/🗒️note/🔨️modules/🧩️widgets/🦀️.rs:282:pub fn widget_fields(block: &NoteBlockNode) -> Option<(&str, &str)> {
🗿️artifacts/🗒️note/🔨️modules/🧩️widgets/🦀️.rs:284:        NoteBlockNode::Widget { widget, state, .. } => Some((widget, state)),
🗿️artifacts/🗒️note/🔨️modules/🧩️widgets/🦀️.rs:290:pub fn widget_block(definition: &NoteWidgetDefinition, ctx: &mut NoteWidgetCreateContext<'_>, state: &DslValue) -> NoteBlockNode {
🗿️artifacts/🗒️note/🔨️modules/🧩️widgets/🦀️.rs:291:    NoteBlockNode::Widget {
🗿️artifacts/🗒️note/🔨️modules/🧩️widgets/🦀️.rs:307:pub fn with_state(block: &NoteBlockNode, next: &DslValue) -> NoteBlockNode {
🗿️artifacts/🗒️note/🔨️modules/🧩️widgets/🦀️.rs:309:    if let NoteBlockNode::Widget { state, .. } = &mut block {
🗿️artifacts/🗒️note/🔨️modules/🧩️widgets/🦀️.rs:321:pub fn block_title(block: &NoteBlockNode) -> &str {
🗿️artifacts/🗒️note/🔨️modules/🧩️widgets/🦀️.rs:331:pub fn placeholder_drawing(block: &NoteBlockNode) -> NoteWidgetExport {
🗿️artifacts/🗒️note/🔨️modules/🧩️widgets/🦀️.rs:401:    pub fn for_block(&self, block: &NoteBlockNode) -> Option<&'static dyn NoteWidget> {
🗿️artifacts/🗒️note/🔨️modules/🧩️widgets/🦀️.rs:413:    pub fn create(&self, id: &str, ctx: &mut NoteWidgetCreateContext<'_>) -> Option<NoteBlockNode> {
🗿️artifacts/🗒️note/🔨️modules/🧩️widgets/🦀️.rs:419:    pub fn validate(&self, block: &NoteBlockNode) -> Result<(), NoteWidgetIssue> {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs:25:use crate::{NoteBlockNode, NoteTextParagraph, NoteTextRun};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs:56:            NoteBlockNode::Text { x, y, width, height, .. }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs:57:            | NoteBlockNode::Image { x, y, width, height, .. }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs:58:            | NoteBlockNode::Table { x, y, width, height, .. }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs:59:            | NoteBlockNode::Math { x, y, width, height, .. }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs:60:            | NoteBlockNode::Ink { x, y, width, height, .. }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs:61:            | NoteBlockNode::Group { x, y, width, height, .. } => (*x, *y, *width, *height),
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs:71:fn note_block_transform(block: &NoteBlockNode) -> SemioTransform {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs:73:        NoteBlockNode::Text { x, y, rotation, .. }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs:74:        | NoteBlockNode::Image { x, y, rotation, .. }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs:75:        | NoteBlockNode::Table { x, y, rotation, .. }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs:76:        | NoteBlockNode::Math { x, y, rotation, .. }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs:77:        | NoteBlockNode::Ink { x, y, rotation, .. }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs:78:        | NoteBlockNode::Group { x, y, rotation, .. } => (*x, *y, *rotation),
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs:145:fn draw_node_from_note_block(block: &NoteBlockNode, document: &NoteSnapshot, styles: &mut Vec<DrawStyle>) -> Option<DrawNode> {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs:148:        NoteBlockNode::Text { content, font_size, .. } => {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs:153:        NoteBlockNode::Image { image_key, width, height, .. } => match document.assets.get(image_key) {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs:160:        NoteBlockNode::Ink { points, stroke_width, color, .. } => {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs:170:        NoteBlockNode::Table { width, height, .. } | NoteBlockNode::Math { width, height, .. } | NoteBlockNode::Group { width, height, .. } => {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs:248:fn ink_block_from_points(ids: &mut crate::schema::NoteIdOwner, points: &[[f64; 2]]) -> NoteBlockNode {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs:260:    NoteBlockNode::Ink {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs:276:fn text_block_from_dwg(ids: &mut crate::schema::NoteIdOwner, at: &[f64; 3], height: f64, rotation: f64, content: &str) -> NoteBlockNode {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs:280:    NoteBlockNode::Text {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📐️dxf/🔖️r12/✳️any/🦀️.rs:7:use crate::{NoteBlockNode};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📐️dxf/🔖️r12/✳️any/🦀️.rs:34:                snap.blocks.push(NoteBlockNode::Ink {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📷️png/🔖️1.2/✳️any/🦀️.rs:9:use crate::{NoteBlockNode, NoteImageAsset};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📷️png/🔖️1.2/✳️any/🦀️.rs:55:        snap.blocks.push(NoteBlockNode::Image { id: "png-image-1".into(), name: "PNG".into(), x: 0.0, y: 0.0, width: png.width.max(1) as f64, height: png.height.max(1) as f64, rotation: 0.0, visible: true, locked: false, image_key: key });
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📖️pdf/🔖️1.4/🧱️pdf-page-text/🦀️.rs:5:use crate::{NoteBlockNode, NoteTextParagraph, NoteTextRun};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📖️pdf/🔖️1.4/🧱️pdf-page-text/🦀️.rs:32:        snap.blocks.push(NoteBlockNode::Text {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🦀️.rs:8:use crate::{NoteBlockNode, NoteSnapshot, NoteTextParagraph, NoteTextRun};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🦀️.rs:29:        snap.blocks.push(NoteBlockNode::Text {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🟦️.ts:2:import type { NoteSnapshot, NoteBlockNode, NoteImageAsset, ArtifactLink } from "../../../🧬️schema/📸️snapshot/🟦️.ts";
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🟦️.ts:193:  async block(key: bigint): Promise<NoteBlockNode> {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🟦️.ts:205:  async shallow(key: bigint): Promise<NoteBlockNode> {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:4:use crate::{NoteBlockNode, NoteImageAsset, NoteTableCell, NoteTextChild, NoteTextParagraph, NoteTextRun};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:28:fn common(block: &NoteBlockNode) -> (&str, &str, [f64; 5], bool, bool) {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:30:        NoteBlockNode::Text { id, name, x, y, width, height, rotation, visible, locked, .. } |
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:31:        NoteBlockNode::Image { id, name, x, y, width, height, rotation, visible, locked, .. } |
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:32:        NoteBlockNode::Table { id, name, x, y, width, height, rotation, visible, locked, .. } |
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:33:        NoteBlockNode::Math { id, name, x, y, width, height, rotation, visible, locked, .. } |
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:34:        NoteBlockNode::Ink { id, name, x, y, width, height, rotation, visible, locked, .. } |
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:35:        NoteBlockNode::Group { id, name, x, y, width, height, rotation, visible, locked, .. } => (id, name, [*x, *y, *width, *height, *rotation], *visible, *locked),
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:39:fn kind(block: &NoteBlockNode) -> &'static str { match block { NoteBlockNode::Text {..} => "text", NoteBlockNode::Image {..} => "image", NoteBlockNode::Table {..} => "table", NoteBlockNode::Math {..} => "math", NoteBlockNode::Ink {..} => "ink", NoteBlockNode::Group {..} => "group" } }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:79:            NoteBlockNode::Text { content, font_weight, align, .. } => {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:85:            NoteBlockNode::Image { image_key, .. } => { budget.rows(1)?; budget.scalars(1 + usize::from(snapshot.assets.contains_key(image_key)))?; budget.text(image_key)?; }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:86:            NoteBlockNode::Table { columns, rows, .. } => { budget.rows(columns.len().checked_add(rows.len()).ok_or_else(||invalid("note row count overflow"))?)?; budget.scalars(columns.len().checked_add(rows.len()).and_then(|count| count.checked_mul(3)).ok_or_else(||invalid("note scalar count overflow"))?)?; for column in columns { budget.text(column)?; } for row in rows { budget.rows(row.len())?; for cell in row { budget.scalars(3)?; budget.text(&cell.content)?; } } }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:87:            NoteBlockNode::Math { tex, .. } => { budget.rows(1)?; budget.scalars(2)?; budget.text(tex)?; }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:88:            NoteBlockNode::Ink { points, .. } => { budget.rows(1usize.checked_add(points.len()).ok_or_else(||invalid("note row count overflow"))?)?; budget.scalars(points.len().checked_mul(5).and_then(|count| count.checked_add(6)).ok_or_else(||invalid("note scalar count overflow"))?)?; }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:89:            NoteBlockNode::Group { children, .. } => { budget.control.check_rows(budget.rows.checked_add(stack.len()).and_then(|count| count.checked_add(children.len())).ok_or_else(||invalid("note row count overflow"))?)?; for child in children{push_borrowed(&mut stack,(child,depth.checked_add(1).ok_or_else(||invalid("note traversal depth overflow"))?),budget.control)?;} }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:97:    fn block(value:&NoteBlockNode,rows:&mut usize,maximum:usize,control:&mut semio_framework_value::NativeEncodeControl<'_>)->Result<(),ValueError>{
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:101:                NoteBlockNode::Text{content,..}=>{add(rows,1,maximum)?;add(rows,content.paragraphs.len(),maximum)?;for paragraph in &content.paragraphs{add(rows,paragraph.runs.len(),maximum)?;control.step()?;}}
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:102:                NoteBlockNode::Image{..}|NoteBlockNode::Math{..}=>add(rows,1,maximum)?,
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:103:                NoteBlockNode::Table{columns,rows:table,..}=>{add(rows,columns.len(),maximum)?;add(rows,table.len(),maximum)?;for row in table{add(rows,row.len(),maximum)?;control.step()?;}}
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:104:                NoteBlockNode::Ink{points,..}=>{add(rows,1,maximum)?;add(rows,points.len(),maximum)?;}
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:105:                NoteBlockNode::Group{children,..}=>{rows.checked_add(children.len()).filter(|rows|*rows<=maximum).ok_or_else(||invalid("note owned encoding exceeds row limit"))?;for child in children{block(child,rows,maximum,control)?;}}
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:136:    fn retire_sqlite_snapshot(mut self){let mut pending=std::mem::take(&mut self.blocks);while let Some(block)=pending.pop(){if let NoteBlockNode::Group{mut children,..}=block{pending.append(&mut children);}}}
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:194:                NoteBlockNode::Text { content, font_size, font_weight, align, .. } => {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:198:                NoteBlockNode::Image { image_key, .. } => { let phase=out.phase();let position=out.search_frontier(&assets,|candidate,control|sqlite_snapshot::transfer::compare_text(candidate.0,image_key,phase,control))?;let asset=position.map_or(C::Null,|position|C::Integer(assets[position].1));out.insert_key("note_image",block_id,&[C::Text(image_key),asset])?; }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:199:                NoteBlockNode::Table { columns, rows, .. } => {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:203:                NoteBlockNode::Math { tex, display_mode, .. } => { out.insert_key("note_math", block_id, &[C::Text(tex), bool_cell(*display_mode)])?; }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:204:                NoteBlockNode::Ink { points, stroke_width, color, .. } => { let cells=[C::Real(*stroke_width),C::Real(color[0]),C::Real(color[1]),C::Real(color[2]),C::Real(color[3])]; out.insert_key("note_ink", block_id, &cells)?; for (ordinal, point) in points.iter().enumerate() { out.insert("note_point", &[C::Integer(block_id), C::Integer(ordinal as i64), C::Real(point[0]), C::Real(point[1])])?; } }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:205:                NoteBlockNode::Group { children, .. } => { for(ordinal,child)in children.iter().enumerate().rev(){out.push_frontier(&mut stack,(child,Some(block_id),ordinal))?;} }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:284:    fn block(&mut self,key:i64)->Result<NoteBlockNode,ValueError>{
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:286:        let children=if matches!(node,NoteBlockNode::Group{..}){self.ordered("note_block",Some(key))}else{Vec::new()};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:291:                let children=if matches!(node,NoteBlockNode::Group{..}){self.ordered("note_block",Some(child.rowid))}else{Vec::new()};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:295:                if let Some((NoteBlockNode::Group{children,..},_))=pending.last_mut(){children.push(node);}else if pending.is_empty(){return Ok(node);}else{return Err(invalid("note child belongs to a non-group block"));}
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:300:    fn block_shallow(&mut self, key: i64) -> Result<NoteBlockNode,ValueError> {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:312:                NoteBlockNode::Text { id, name, x, y, width, height, rotation, visible, locked, content: NoteTextChild { handle, paragraphs }, font_size: detail.real(6)?, font_weight: self.text(detail,7)?, align: self.text(detail,8)? }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:317:                NoteBlockNode::Image { id, name, x, y, width, height, rotation, visible, locked, image_key: self.text(detail,1)? }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:322:                NoteBlockNode::Table { id, name, x, y, width, height, rotation, visible, locked, columns, rows }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:324:            "math" => { let detail = self.take("note_math", key)?; NoteBlockNode::Math { id, name, x, y, width, height, rotation, visible, locked, tex: self.text(detail,1)?, display_mode: bool_at(detail, 2)? } }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:325:            "ink" => { let detail = self.take("note_ink", key)?; let mut points = Vec::new(); for point in self.ordered("note_point", Some(key)) { self.take("note_point", point.rowid)?; points.push([point.real(3)?, point.real(4)?]); } NoteBlockNode::Ink { id, name, x, y, width, height, rotation, visible, locked, points, stroke_width: detail.real(1)?, color: [detail.real(2)?, detail.real(3)?, detail.real(4)?, detail.real(5)?] } }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:326:            "group" => NoteBlockNode::Group { id, name, x, y, width, height, rotation, visible, locked, children:Vec::new() },
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:352:            let NoteBlockNode::Group { x, rotation, .. } = &mut snapshot.blocks[0] else { panic!("neutral group"); };
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:399:            let bits=u64::from_str_radix(case["bits"].as_str().unwrap(),16).unwrap();let value=f64::from_bits(bits);let mut snapshot=fixture();snapshot.grid_spacing=Some(value);snapshot.grid_subdivisions=None;snapshot.grid_opacity=Some(value);snapshot.pencil_width=Some(value);snapshot.assets.get_mut("image-1").unwrap().width=Some(value);let NoteBlockNode::Group{x,rotation,..}=&mut snapshot.blocks[0]else{panic!("group");};*x=value;*rotation=value;
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:400:            let db=snapshot.to_sqlite_database(&mut Control::new(&mut |_|true,limits)).unwrap();let file=sqlite_snapshot::export_sqlite_database(&db,limits,&mut |_|true).unwrap();let loaded=sqlite_snapshot::import_sqlite_database(&file,limits,&mut |_|true).unwrap();let restored=NoteSnapshot::from_sqlite_database(&loaded,&mut Control::new(&mut |_|true,limits)).unwrap();assert_eq!(restored.grid_spacing.unwrap().to_bits(),bits);assert!(restored.grid_subdivisions.is_none());assert_eq!(restored.grid_opacity.unwrap().to_bits(),bits);assert_eq!(restored.pencil_width.unwrap().to_bits(),bits);assert_eq!(restored.assets["image-1"].width.unwrap().to_bits(),bits);assert!(restored.assets["image-1"].height.is_none());let NoteBlockNode::Group{x,rotation,..}=&restored.blocks[0]else{panic!("group");};assert_eq!(x.to_bits(),bits);assert_eq!(rotation.to_bits(),bits);
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:407:        use std::{io::Write,process::{Command,Stdio}};let plan:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/🌲️deep.json")).unwrap();let depth=plan["depth"].as_u64().unwrap() as usize;let mut node=NoteBlockNode::Math{id:plan["leafId"].as_str().unwrap().into(),name:"deep leaf".into(),x:0.0,y:0.0,width:10.0,height:10.0,rotation:0.0,visible:true,locked:false,tex:plan["leafText"].as_str().unwrap().into(),display_mode:true};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:408:        for level in 0..depth{node=NoteBlockNode::Group{id:format!("group-{level}"),name:"nested group".into(),x:0.0,y:0.0,width:10.0,height:10.0,rotation:0.0,visible:true,locked:false,children:vec![node]};}
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:412:        let loaded=sqlite_snapshot::import_sqlite_database(&bytes,limits,&mut |_|true).unwrap();let restored=NoteSnapshot::from_sqlite_database(&loaded,&mut Control::new(&mut |_|true,limits)).unwrap();let mut node=&restored.blocks[0];for _ in 0..depth{let NoteBlockNode::Group{children,..}=node else{panic!("group expected");};assert_eq!(children.len(),1);node=&children[0];}let NoteBlockNode::Math{id,tex,..}=node else{panic!("leaf expected");};assert_eq!(id,plan["leafId"].as_str().unwrap());assert_eq!(tex,plan["leafText"].as_str().unwrap());
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:434:        let NoteBlockNode::Group { children, .. } = &changed.blocks[0] else { panic!("group expected") };
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:435:        let NoteBlockNode::Text { content, .. } = &children[0] else { panic!("text expected") };
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:460:        let mut large = snapshot; let NoteBlockNode::Group { children, .. } = &mut large.blocks[0] else { panic!("group expected") }; let NoteBlockNode::Text { content, .. } = &mut children[0] else { panic!("text expected") };
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/📸️snapshot/🦀️.rs:48:use crate::{NoteBlockNode, NoteImageAsset, NOTE_DOCUMENT_SCHEMA};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs:6:use crate::{NoteBlockNode, NoteImageAsset, NoteTableCell, NoteTextParagraph, NoteTextRun, NOTE_DOCUMENT_SCHEMA};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs:35:            NoteBlockNode::Text {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs:50:            NoteBlockNode::Table {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/📸️snapshot/🧪️tests/🔬️semio-protocol-conformance/📦️packages/🦀️rust/🦀️.rs:13:pub use semio_s_artifact_note_note_schema::{NoteBlockNode, NoteImageAsset, NoteTextParagraph, NoteTextRun, note_text_child_record};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🔬️pdf-page-contract/🦀️.rs:1:use crate::NoteBlockNode;
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🔬️pdf-page-contract/🦀️.rs:46:        let NoteBlockNode::Text { width, height, content, .. } = &note.blocks[0] else { panic!("PDF page text block") };
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🔬️media/🦀️.rs:1:use crate::{NoteBlockNode, NoteTextParagraph, NoteTextRun};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🔬️media/🦀️.rs:47:    let ink_count = document.blocks.iter().filter(|block| matches!(block, NoteBlockNode::Ink { .. })).count();
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🔬️media/🦀️.rs:48:    let text_count = document.blocks.iter().filter(|block| matches!(block, NoteBlockNode::Text { .. })).count();
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🔬️media/🦀️.rs:51:    if let Some(NoteBlockNode::Ink { points, .. }) = document.blocks.iter().find(|block| matches!(block, NoteBlockNode::Ink { .. })) {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🔬️media/🦀️.rs:56:    if let Some(NoteBlockNode::Text { content, .. }) = document.blocks.iter().find(|block| matches!(block, NoteBlockNode::Text { .. })) {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🔬️media/🦀️.rs:82:    document.blocks.push(NoteBlockNode::Text {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🔬️media/🦀️.rs:97:    document.blocks.push(NoteBlockNode::Ink {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🔬️media/🦀️.rs:111:    document.blocks.push(NoteBlockNode::Table {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🔬️media/🦀️.rs:142:    document.blocks.push(NoteBlockNode::Image { id: "im1".into(), name: "Image".into(), x: 0.0, y: 0.0, width: 4.0, height: 4.0, rotation: 0.0, visible: true, locked: false, image_key: "asset-1".into() });
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🔬️media/🦀️.rs:155:    if let NoteBlockNode::Text { visible, .. } = &mut hidden {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📐️dxf/🔖️r12/✳️any/🦀️.rs:8:use crate::{NoteBlockNode, NoteSnapshot};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📐️dxf/🔖️r12/✳️any/🦀️.rs:26:            if let NoteBlockNode::Ink { points, .. } = block {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📖️pdf/🔖️1.4/🧱️pdf-page-text/🦀️.rs:5:use crate::{NoteBlockNode};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📖️pdf/🔖️1.4/🧱️pdf-page-text/🦀️.rs:29:            if let NoteBlockNode::Text { content, .. } = block {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/🦀️.rs:74:use crate::{NoteBlockNode, NoteImageAsset, NOTE_DOCUMENT_SCHEMA};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/🦀️.rs:111:use crate::NoteBlockNode;
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs:4:use crate::{NoteBlockNode, NoteImageAsset, NoteTableCell, NoteTextParagraph, NoteTextRun, NOTE_DOCUMENT_SCHEMA};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs:31:            NoteBlockNode::Text {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs:54:            NoteBlockNode::Image { id: "image-1".into(), name: "Image".into(), x: 10.0, y: 10.0, width: 240.0, height: 160.0, rotation: 15.0, visible: false, locked: true, image_key: "asset-1".into() },
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs:55:            NoteBlockNode::Table {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs:68:            NoteBlockNode::Math { id: "math-1".into(), name: "Math".into(), x: 30.0, y: 30.0, width: 200.0, height: 80.0, rotation: 0.0, visible: true, locked: false, tex: "\\int_0^1 x\\,dx".into(), display_mode: true },
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs:69:            NoteBlockNode::Ink {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs:83:            NoteBlockNode::Group {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs:93:                children: vec![NoteBlockNode::Text {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🔮️oracles/🔣️.json:72:      "rationale": "🖊️ THE CARRIER READER for note's DXF export, and already the qualifying reference `s.stdio.dxf@r12/✳️any` registers under `dxf-crate-r12-mutate` (this repository's `🔒️dependencies.json`) — reused here for the SAME crate reading the SAME `print_dxf_document` text this subset's own `NoteIntoDxf` serializer calls (`../🚪️io/📤️export/🧵️serializers/🗿️artifacts/📐️dxf/🔖️r12/✳️any/🦀️.rs`), so nothing new is being asked of `dxf` — only a second registration of an already-qualified crate against a second subset's vocabulary.\n\nWHAT IT CAN AND CANNOT WITNESS, read from the serializer's own body rather than assumed. `NoteIntoDxf::serialize` walks `flatten_blocks(&from.blocks)` and emits a `DxfEntity::Line` for every consecutive pair of an `Ink` block's OWN `points` array — nothing else: `if let NoteBlockNode::Ink { points, .. } = block { for pair in points.windows(2) { entities.push(DxfEntity::Line { start: [pair[0][0], pair[0][1], 0.0], end: [pair[1][0], pair[1][1], 0.0], layer: \"0\".into(), unknown_group_codes: Vec::new() }); } }`. Three consequences, each MEASURED against the serializer body rather than guessed: (1) `points` are written RAW, with no `block.x`/`block.y`/`rotation` transform applied anywhere in this function — so `move-block`, `drag-blocks`, `resize-block` and `move-block-to-container` produce byte-IDENTICAL DXF output regardless of the mutation; only `edit-block-ink-stroke` (which rewrites `points` itself) and existence changes (`create-block`/`delete-block`/`delete-blocks`/`duplicate-block`/`duplicate-blocks` when they add or remove an Ink block) are witnessable. (2) `flatten_blocks` is never filtered by `block_visible` here — unlike the SVG bridge below — so `change-block-visible`/`change-block-locked` leave the DXF output unchanged even though the block visually disappears in SVG; this is a genuine cross-carrier inconsistency in the subject, not a limitation of the oracle, and is reported rather than worked around. (3) the `Line` entity carries no width/color field, so `change-block-ink-width` is invisible here (it IS visible via the SVG carrier's stroke-width style). Every other block kind (Text/Image/Table/Math/Group) and every document-root setting (grid/snap/pencil/eraser/rename-note) never reaches this serializer at all."
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔣️.json:36:        "$ref": "#/$defs/NoteBlockNode"
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔣️.json:148:    "NoteBlockNode": {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔣️.json:509:                "$ref": "#/$defs/NoteBlockNode"
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🟦️.ts:15:  blocks: NoteBlockNode[];
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🟦️.ts:39:export type NoteBlockNode = NoteBlockFrame & (
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🟦️.ts:45:  { kind: "group"; children: NoteBlockNode[] }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🟦️.ts:105:export function parseNoteBlockNode(value: unknown, at = "$"): NoteBlockNode {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🟦️.ts:114:    group: { children: noteArray(parseNoteBlockNode) },
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🟦️.ts:118:  return parseNoteRecord(value, fields, ["kind", "id", "name", "x", "y", "width", "height", ...Object.keys(variants[kind])], at) as unknown as NoteBlockNode;
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🟦️.ts:122:  schema: noteString, id: noteString, title: noteNullable(noteString), blocks: noteArray(parseNoteBlockNode),
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔗️.graphql:7:  blocks: [NoteBlockNode!]!
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔗️.graphql:19:interface NoteBlockNode { kind: String! id: String! name: String! x: Float! y: Float! width: Float! height: Float! rotation: Float visible: Boolean locked: Boolean }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔗️.graphql:20:type NoteTextBlock implements NoteBlockNode { kind: String! id: String! name: String! x: Float! y: Float! width: Float! height: Float! rotation: Float visible: Boolean locked: Boolean content: NoteTextChild! fontSize: Float! fontWeight: String! align: String! }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔗️.graphql:21:type NoteImageBlock implements NoteBlockNode { kind: String! id: String! name: String! x: Float! y: Float! width: Float! height: Float! rotation: Float visible: Boolean locked: Boolean imageKey: String! }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔗️.graphql:22:type NoteTableBlock implements NoteBlockNode { kind: String! id: String! name: String! x: Float! y: Float! width: Float! height: Float! rotation: Float visible: Boolean locked: Boolean columns: [String!]! rows: [[NoteTableCell!]!]! }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔗️.graphql:23:type NoteMathBlock implements NoteBlockNode { kind: String! id: String! name: String! x: Float! y: Float! width: Float! height: Float! rotation: Float visible: Boolean locked: Boolean tex: String! displayMode: Boolean! }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔗️.graphql:24:type NoteStrokeBlock implements NoteBlockNode { kind: String! id: String! name: String! x: Float! y: Float! width: Float! height: Float! rotation: Float visible: Boolean locked: Boolean points: [[Float!]!]! strokeWidth: Float! color: [Float!]! }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔗️.graphql:25:type NoteGroupBlock implements NoteBlockNode { kind: String! id: String! name: String! x: Float! y: Float! width: Float! height: Float! rotation: Float visible: Boolean locked: Boolean children: [NoteBlockNode!]! }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:22:    pub blocks: Vec<NoteBlockNode>,
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:162:pub fn block_id(block: &NoteBlockNode) -> &str {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:164:        NoteBlockNode::Text { id, .. } | NoteBlockNode::Image { id, .. } | NoteBlockNode::Table { id, .. } | NoteBlockNode::Math { id, .. } | NoteBlockNode::Ink { id, .. } | NoteBlockNode::Group { id, .. } | NoteBlockNode::Widget { id, .. } => id,
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:168:pub fn block_name(block: &NoteBlockNode) -> &str {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:170:        NoteBlockNode::Text { name, .. } | NoteBlockNode::Image { name, .. } | NoteBlockNode::Table { name, .. } | NoteBlockNode::Math { name, .. } | NoteBlockNode::Ink { name, .. } | NoteBlockNode::Group { name, .. } | NoteBlockNode::Widget { name, .. } => name,
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:174:pub fn block_kind(block: &NoteBlockNode) -> &str {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:176:        NoteBlockNode::Text { .. } => "text",
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:177:        NoteBlockNode::Image { .. } => "image",
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:178:        NoteBlockNode::Table { .. } => "table",
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:179:        NoteBlockNode::Math { .. } => "math",
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:180:        NoteBlockNode::Ink { .. } => "stroke",
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:181:        NoteBlockNode::Group { .. } => "group",
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:182:        NoteBlockNode::Widget { widget, .. } => widget,
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:186:pub fn block_visible(block: &NoteBlockNode) -> bool {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:188:        NoteBlockNode::Text { visible, .. } | NoteBlockNode::Image { visible, .. } | NoteBlockNode::Table { visible, .. } | NoteBlockNode::Math { visible, .. } | NoteBlockNode::Ink { visible, .. } | NoteBlockNode::Group { visible, .. } | NoteBlockNode::Widget { visible, .. } => *visible,
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:192:pub fn block_locked(block: &NoteBlockNode) -> bool {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:194:        NoteBlockNode::Text { locked, .. } | NoteBlockNode::Image { locked, .. } | NoteBlockNode::Table { locked, .. } | NoteBlockNode::Math { locked, .. } | NoteBlockNode::Ink { locked, .. } | NoteBlockNode::Group { locked, .. } | NoteBlockNode::Widget { locked, .. } => *locked,
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:202:pub fn block_tree_row_id(block: &NoteBlockNode) -> String {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:210:pub fn find_block<'a>(blocks: &'a [NoteBlockNode], target_id: &str) -> Option<&'a NoteBlockNode> {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:215:        if let NoteBlockNode::Group { children, .. } = block {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:227:pub fn find_block_location(blocks: &[NoteBlockNode], target_id: &str) -> Option<(Option<String>, usize)> {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:232:        if let NoteBlockNode::Group { id, children, .. } = block {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:245:pub fn container_len(blocks: &[NoteBlockNode], parent: Option<&str>) -> Option<usize> {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:249:            NoteBlockNode::Group { children, .. } => Some(children.len()),
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:255:pub fn flatten_blocks(blocks: &[NoteBlockNode]) -> Vec<&NoteBlockNode> {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:257:    fn visit<'a>(blocks: &'a [NoteBlockNode], out: &mut Vec<&'a NoteBlockNode>) {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:260:            if let NoteBlockNode::Group { children, .. } = block {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:270:pub fn create_block_by_kind(owner: &mut NoteIdOwner, kind: &str, x: f64, y: f64) -> Option<NoteBlockNode> {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:274:pub fn remove_block_from_tree(blocks: &mut Vec<NoteBlockNode>, target_id: &str) -> bool {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:280:        if let NoteBlockNode::Group { children, .. } = block {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:289:pub fn reid_block_tree(owner: &mut NoteIdOwner, block: &mut NoteBlockNode, rename_top: bool) {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:291:    let recovered_paragraphs = if let NoteBlockNode::Text { content, .. } = &*block { Some(crate::note_block_text(content)) } else { None };
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:293:        NoteBlockNode::Text { id, name, .. } | NoteBlockNode::Image { id, name, .. } | NoteBlockNode::Table { id, name, .. } | NoteBlockNode::Math { id, name, .. } | NoteBlockNode::Ink { id, name, .. } | NoteBlockNode::Group { id, name, .. } | NoteBlockNode::Widget { id, name, .. } => {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:300:    if let (NoteBlockNode::Text { id, content, .. }, Some(paragraphs)) = (&mut *block, recovered_paragraphs) {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:303:    if let NoteBlockNode::Group { children, .. } = block {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:310:pub fn clone_block(owner: &mut NoteIdOwner, block: &NoteBlockNode) -> NoteBlockNode {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:316:pub fn offset_block_tree(block: &mut NoteBlockNode, dx: f64, dy: f64) {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:318:        NoteBlockNode::Text { x, y, .. } | NoteBlockNode::Image { x, y, .. } | NoteBlockNode::Table { x, y, .. } | NoteBlockNode::Math { x, y, .. } | NoteBlockNode::Ink { x, y, .. } | NoteBlockNode::Group { x, y, .. } | NoteBlockNode::Widget { x, y, .. } => {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:323:    if let NoteBlockNode::Group { children, .. } = block {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:330:pub fn insert_after(blocks: &mut Vec<NoteBlockNode>, target_id: &str, block: NoteBlockNode) -> bool {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:336:        if let NoteBlockNode::Group { children, .. } = entry {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:345:pub fn insert_block(blocks: &mut Vec<NoteBlockNode>, parent_id: Option<&str>, index: usize, block: NoteBlockNode) {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:348:            if let NoteBlockNode::Group { id, children, .. } = node {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:363:pub fn update_block_in_tree(blocks: &mut [NoteBlockNode], target_id: &str, next_block: NoteBlockNode) -> bool {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:369:        if let NoteBlockNode::Group { children, .. } = block {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:378:pub fn mutate_block_in_tree(blocks: &mut [NoteBlockNode], target_id: &str, mutator: &mut impl FnMut(&NoteBlockNode) -> NoteBlockNode) -> bool {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:384:        if let NoteBlockNode::Group { children, .. } = block {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:393:pub fn block_bounds(block: &NoteBlockNode) -> (f64, f64, f64, f64) {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:395:        NoteBlockNode::Text { x, y, width, height, .. }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:396:        | NoteBlockNode::Image { x, y, width, height, .. }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:397:        | NoteBlockNode::Table { x, y, width, height, .. }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:398:        | NoteBlockNode::Math { x, y, width, height, .. }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:399:        | NoteBlockNode::Ink { x, y, width, height, .. }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:400:        | NoteBlockNode::Group { x, y, width, height, .. }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:401:        | NoteBlockNode::Widget { x, y, width, height, .. } => (*x, *y, *width, *height),
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:433:pub use crate::NoteBlockNode;
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:482:pub enum NoteBlockNode {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:592:        children: Vec<NoteBlockNode>,
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs:629:/// 🌉 REAL bidirectional converter between one `NoteBlockNode::Text`'s paragraph/run working
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🛰️.proto:9:  repeated NoteBlockNode blocks = 4;
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🛰️.proto:21:message NoteBlockNode { oneof kind { NoteTextBlock text = 1; NoteImageBlock image = 2; NoteTableBlock table = 3; NoteMathBlock math = 4; NoteStrokeBlock stroke = 5; NoteGroupBlock group = 6; } }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🛰️.proto:27:message NoteGroupBlock { string id = 1; string name = 2; double x = 3; double y = 4; double width = 5; double height = 6; optional double rotation = 7; optional bool visible = 8; optional bool locked = 9; repeated NoteBlockNode children = 10; }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs:4:use crate::{NoteBlockNode, NoteImageAsset, NOTE_DOCUMENT_SCHEMA};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs:25:    pub blocks: Vec<NoteBlockNode>,
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🔗️.graphql:1:# import NoteBlockNode, NoteImageAssetEntry from "../🔗️.graphql"
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🔗️.graphql:8:  blocks: [NoteBlockNode!]!
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🧪️tests/🔬️round-trip/🦀️.rs:10:use crate::NoteBlockNode;
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🧪️tests/🔬️round-trip/🦀️.rs:22:    snapshot.blocks.push(NoteBlockNode::Text {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts:2:import { parseNoteRecord, noteDocumentFields, type NoteBlockNode, type NoteImageAsset, type ArtifactLink } from "../🟦️.ts";
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts:4:export type { NoteBlockNode, NoteImageAsset, ArtifactLink } from "../🟦️.ts";
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts:13:  blocks: NoteBlockNode[];
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🛰️.proto:9:  repeated NoteBlockNode blocks = 4;
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔬️unit/🦀️.rs:19:    let group = NoteBlockNode::Group { id: "group-1".into(), name: "Group".into(), x: 0.0, y: 0.0, width: 100.0, height: 100.0, rotation: 0.0, visible: true, locked: false, children: vec![child] };
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔬️unit/🦀️.rs:21:    if let NoteBlockNode::Group { children, .. } = &cloned {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🪪️document/🟦️.ts:13:import type { NoteBlockNode, NoteImageAsset, NoteArtifact } from "../../🟦️.ts";
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🪪️document/🟦️.ts:20:function blockJson(value: NoteBlockNode): unknown {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔗️.graphql:7:  blocks: [NoteBlockNode!]!
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔗️.graphql:19:type NoteBlockNode {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🟦️.ts:2:import type { NoteBlockNode, NoteImageAsset } from "../🟦️.ts";
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🟦️.ts:82:  block: NoteBlockNode;
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🟦️.ts:100:  block: NoteBlockNode;
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🟦️.ts:106:  blocks: NoteBlockNode[];
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🛰️.proto:8:  repeated NoteBlockNode blocks = 4;
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🛰️.proto:20:message NoteBlockNode {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🦀️.rs:255:pub fn create_block(block: crate::NoteBlockNode, parent_id: Option<String>, index: Option<usize>) -> NoteMutation {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🦀️.rs:280:pub fn duplicate_block(source_id: String, block: crate::NoteBlockNode) -> NoteMutation {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🦀️.rs:285:pub fn duplicate_blocks(source_ids: Vec<String>, blocks: Vec<crate::NoteBlockNode>) -> NoteMutation {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧪️tests/🔬️kinds-catalog/📦️packages/🦀️rust/🦀️.rs:14:pub use semio_s_artifact_note_note_schema::{NoteBlockNode, NoteCamera};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs:9:use crate::{NoteBlockNode, NoteImageAsset};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs:26:    snapshot.blocks.push(NoteBlockNode::Text {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs:41:    snapshot.blocks.push(NoteBlockNode::Ink { id: "b2".into(), name: "Ink".into(), x: 0.0, y: 0.0, width: 1.0, height: 1.0, rotation: 0.0, visible: true, locked: false, points: vec![[0.0, 0.0]], stroke_width: 3.0, color: [0.0, 0.0, 0.0, 1.0] });
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs:42:    snapshot.blocks.push(NoteBlockNode::Table {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs:55:    snapshot.blocks.push(NoteBlockNode::Math { id: "b4".into(), name: "Math".into(), x: 0.0, y: 0.0, width: 100.0, height: 40.0, rotation: 0.0, visible: true, locked: false, tex: "x".into(), display_mode: true });
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs:114:    let new_block = NoteBlockNode::Text {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs:140:    base.blocks.push(NoteBlockNode::Group { id: "g1".into(), name: "Group".into(), x: 0.0, y: 0.0, width: 200.0, height: 200.0, rotation: 0.0, visible: true, locked: false, children: Vec::new() });
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs:157:    base.blocks.push(NoteBlockNode::Group { id: "g1".into(), name: "Group".into(), x: 0.0, y: 0.0, width: 200.0, height: 200.0, rotation: 0.0, visible: true, locked: false, children: Vec::new() });
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs:189:    let new_block = NoteBlockNode::Text {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs:224:    let existing = NoteBlockNode::Text {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs:297:    let block = NoteBlockNode::Text {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/🦀️.rs:11:pub use semio_s_artifact_note_note_schema::{NOTE_DOCUMENT_SCHEMA, NoteBlockNode, NoteImageAsset, NoteTableCell, NoteTextChild, NoteTextParagraph, NoteTextRun, note_text_child_handle, note_text_child_record};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs:7:use crate::{NoteBlockNode, NoteImageAsset, NoteSnapshot, NoteTableCell, NoteTextChild};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs:77:    Add { parent_id: Option<String>, index: usize, block: NoteBlockNode },
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs:167:fn common_mut(block: &mut NoteBlockNode) -> CommonMut<'_> {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs:169:        NoteBlockNode::Text { name, x, y, width, height, rotation, visible, locked, .. }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs:170:        | NoteBlockNode::Image { name, x, y, width, height, rotation, visible, locked, .. }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs:171:        | NoteBlockNode::Table { name, x, y, width, height, rotation, visible, locked, .. }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs:172:        | NoteBlockNode::Math { name, x, y, width, height, rotation, visible, locked, .. }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs:173:        | NoteBlockNode::Ink { name, x, y, width, height, rotation, visible, locked, .. }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs:174:        | NoteBlockNode::Group { name, x, y, width, height, rotation, visible, locked, .. } => CommonMut { name, x, y, width, height, rotation, visible, locked },
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs:178:fn common_values(block: &NoteBlockNode) -> NoteBlockPatch {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs:180:        NoteBlockNode::Text { name, x, y, width, height, rotation, visible, locked, .. }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs:181:        | NoteBlockNode::Image { name, x, y, width, height, rotation, visible, locked, .. }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs:182:        | NoteBlockNode::Table { name, x, y, width, height, rotation, visible, locked, .. }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs:183:        | NoteBlockNode::Math { name, x, y, width, height, rotation, visible, locked, .. }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs:184:        | NoteBlockNode::Ink { name, x, y, width, height, rotation, visible, locked, .. }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs:185:        | NoteBlockNode::Group { name, x, y, width, height, rotation, visible, locked, .. } => (name, x, y, width, height, rotation, visible, locked),
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs:257:fn write_patch(block: &mut NoteBlockNode, patch: &NoteBlockPatch) -> Result<(), MutationApplyError> {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs:271:                    NoteBlockNode::$variant { $field, .. } => *$field = value.clone(),
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs:289:            NoteBlockNode::Table { columns, rows, .. } => write_table(columns, rows, edits)?,
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs:327:    pub fn restoring(&self, before: &NoteBlockNode) -> Self {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs:341:            NoteBlockNode::Text { content, font_size, font_weight, align, .. } => {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs:347:            NoteBlockNode::Image { image_key, .. } => restore.image_key = self.image_key.as_ref().map(|_| image_key.clone()),
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs:348:            NoteBlockNode::Table { .. } => restore.table = self.table.as_ref().map(|edits| undo_table(edits)),
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs:349:            NoteBlockNode::Math { tex, display_mode, .. } => {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs:353:            NoteBlockNode::Ink { points, stroke_width, color, .. } => {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs:358:            NoteBlockNode::Group { .. } => {}
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs:366:fn path_to(blocks: &[NoteBlockNode], id: &str) -> Option<Vec<usize>> {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs:371:        if let NoteBlockNode::Group { children, .. } = block {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs:381:fn node_at_mut<'a>(blocks: &'a mut Vec<NoteBlockNode>, path: &[usize]) -> Option<&'a mut NoteBlockNode> {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs:386:        (false, NoteBlockNode::Group { children, .. }) => node_at_mut(children, rest),
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs:391:fn container_mut<'a>(blocks: &'a mut Vec<NoteBlockNode>, parent: Option<&str>) -> Result<&'a mut Vec<NoteBlockNode>, MutationApplyError> {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs:397:        Some(NoteBlockNode::Group { children, .. }) => Ok(children),
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs:402:fn insert_row(blocks: &mut Vec<NoteBlockNode>, parent: Option<&str>, index: usize, block: NoteBlockNode) -> Result<(), MutationApplyError> {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs:411:fn take_row(blocks: &mut Vec<NoteBlockNode>, id: &str) -> Result<NoteBlockNode, MutationApplyError> {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs:418:            Some(NoteBlockNode::Group { children, .. }) => children,
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs:427:    fn apply_rows(&self, blocks: &[NoteBlockNode]) -> MutationApplyResult<Vec<NoteBlockNode>> {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs:527:    pub fn inverse_rows(&self, base: &[NoteBlockNode]) -> Self {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🔗️.graphql:1:# import NoteBlockNode, NoteImageAsset, NoteTextChild, NoteTableCell from "../🔗️.graphql"
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🔗️.graphql:24:type NoteBlockRow { row: NoteBlockRowKind! id: String parentId: String index: Int fromParentId: String fromIndex: Int block: NoteBlockNode patch: NoteBlockPatch }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🧪️tests/🔬️diff-apply/🦀️.rs:2:use crate::{NoteBlockNode, NoteImageAsset, NoteTableCell};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🧪️tests/🔬️diff-apply/🦀️.rs:21:fn text(owner: &mut NoteIdOwner) -> NoteBlockNode {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🧪️tests/🔬️diff-apply/🦀️.rs:25:fn group(owner: &mut NoteIdOwner) -> NoteBlockNode {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🧪️tests/🔬️diff-apply/🦀️.rs:29:fn snapshot_with(blocks: Vec<NoteBlockNode>) -> NoteSnapshot {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🧪️tests/🔬️diff-apply/🦀️.rs:148:        NoteBlockNode::Table { rows, .. } => rows[1].clone(),
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🟦️.ts:2:import { parseNoteBlockNode, parseNoteImageAsset, parseNoteRecord, parseNoteTableCell, parseNoteTextChild, noteBoolean, noteString, noteNullable, noteNumber, noteArray, type NoteValueParser, type NoteBlockNode, type NoteImageAsset, type NoteTableCell, type NoteTextChild, type ArtifactLink } from "../🟦️.ts";
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🟦️.ts:4:export type { NoteBlockNode, NoteImageAsset, NoteTableCell, NoteTextChild, ArtifactLink } from "../🟦️.ts";
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🟦️.ts:50:  | { row: "add"; parentId: string | null; index: number; block: NoteBlockNode }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🟦️.ts:88:  return parseNoteRecord(value, { row: kind(["add", "remove", "move", "patch"] as const), parentId: noteNullable(noteString), index, fromParentId: noteNullable(noteString), fromIndex: index, block: parseNoteBlockNode, id: noteString, patch: parseNoteBlockPatch }, ["row"], at) as unknown as NoteBlockRow;
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🛰️.proto:26:message NoteBlockRow { NoteBlockRowKind row = 1; optional string id = 2; optional string parent_id = 3; optional uint64 index = 4; optional NoteBlockNode block = 5; optional NoteBlockPatch patch = 6; optional string from_parent_id = 7; optional uint64 from_index = 8; }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/🦀️.rs:10:pub use crate::standards::v1::subsets::any::schema::artifact_items_4::{NOTE_DOCUMENT_SCHEMA, NoteBlockNode, NoteCamera, NoteImageAsset, NoteTableCell, NoteTextChild, NoteTextParagraph, NoteTextRun, default_true, default_zoom, note_block_text, note_text_child_handle, note_text_child_record, paragraphs_from_text_snapshot, text_snapshot_from_paragraphs};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🔣️.json:393:              "$ref": "https://json.schemas.assets.semio-tech.com/s/note/note/artifact.json#/$defs/NoteBlockNode"
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/📦️packages/🦀️rust/🦀️.rs:10:pub use semio_s_artifact_note_note_schema::{NOTE_DOCUMENT_SCHEMA, NoteBlockNode, NoteCamera, NoteImageAsset, NoteTableCell, NoteTextChild, NoteTextParagraph, NoteTextRun, note_text_child_record};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧾outline/🦀️.rs:6:use crate::{NoteBlockNode, NoteSnapshot};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧾outline/🦀️.rs:11:fn block_name(block: &NoteBlockNode) -> &str {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧾outline/🦀️.rs:13:        NoteBlockNode::Text { name, .. } | NoteBlockNode::Image { name, .. } | NoteBlockNode::Table { name, .. } | NoteBlockNode::Math { name, .. } | NoteBlockNode::Ink { name, .. } | NoteBlockNode::Group { name, .. } => name,
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧾outline/🦀️.rs:17:fn flatten_blocks<'a>(blocks: &'a [NoteBlockNode], out: &mut Vec<&'a NoteBlockNode>) {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧾outline/🦀️.rs:20:        if let NoteBlockNode::Group { children, .. } = block {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧾outline/🦀️.rs:26:fn block_word_count(block: &NoteBlockNode) -> u32 {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧾outline/🦀️.rs:28:        NoteBlockNode::Text { content, .. } => crate::note_block_text(content).iter().map(|paragraph| paragraph.runs.iter().map(|run| run.text.split_whitespace().count()).sum::<usize>()).sum::<usize>() as u32,
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧾outline/🧪️tests/🔬️unit/🦀️.rs:1:use crate::{NoteBlockNode};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧾outline/🧪️tests/🔬️unit/🦀️.rs:10:fn text_block(id: &str, name: &str, text: &str) -> NoteBlockNode {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧾outline/🧪️tests/🔬️unit/🦀️.rs:12:    NoteBlockNode::Text {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧾outline/🧪️tests/🔬️unit/🦀️.rs:31:    let group = NoteBlockNode::Group { id: "g".into(), name: "Group".into(), x: 0.0, y: 0.0, width: 1.0, height: 1.0, rotation: 0.0, visible: true, locked: false, children: vec![text_block("t1", "Child", "hi")] };
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️support/🦀️.rs:3:use crate::{NoteBlockNode, NoteSnapshot, NOTE_DOCUMENT_SCHEMA};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️support/🦀️.rs:69:    fn visit(blocks: &[NoteBlockNode], parent: Option<&str>, out: &mut Vec<TopologyNode>) {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️support/🦀️.rs:73:            if let NoteBlockNode::Group { children, .. } = block {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🗿️artifact/🦀️.rs:6:use crate::{NoteBlockNode, NoteSnapshot};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🗿️artifact/🦀️.rs:47:fn block_tree_item(block: &NoteBlockNode, windows: &TreeWindows<'_>) -> semio_plugin::UiAssemblyResult<BuiltNode> {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🗿️artifact/🦀️.rs:58:        NoteBlockNode::Group { children, .. } => tree_window_item(windows, item, &row_id, true, children, |child| block_tree_item(child, windows)),
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🗿️artifact/🧪️tests/🔬️unit/🦀️.rs:52:use crate::NoteBlockNode;
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🗿️artifact/🧪️tests/🔬️unit/🦀️.rs:58:fn note_group(id: String, children: Vec<NoteBlockNode>) -> NoteBlockNode {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🗿️artifact/🧪️tests/🔬️unit/🦀️.rs:59:    NoteBlockNode::Group { id: id.clone(), name: id, x: 0.0, y: 0.0, width: 10.0, height: 10.0, rotation: 0.0, visible: true, locked: false, children }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/📦️packages/🦀️rust/🦀️.rs:16:pub use semio_s_artifact_note_note_schema::{NOTE_DOCUMENT_SCHEMA, NoteBlockNode, NoteCamera, NoteImageAsset};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️composite/🟦️.ts:5:/** 📝 One block on the canvas — mirrors `NoteBlockNode`'s tagged-union shape; kept as an opaque bag
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧭️navigator/🟦️.ts:5:/** 📝 One block on the canvas — mirrors `NoteBlockNode`'s tagged-union shape (same shape the
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🖊️ink-apply-events/🧪️tests/🔬️unit/🦀️.rs:2:use crate::NoteBlockNode;
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🖊️ink-apply-events/🧪️tests/🔬️unit/🦀️.rs:37:fn ink_wire_block(block: &NoteBlockNode) -> serde_json::Value {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🖊️ink-apply-events/🧪️tests/🔬️unit/🦀️.rs:52:    assert_eq!(<NoteBlockNode as semio_framework_value::FromValue>::from_value(value).expect("note block"), block);
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🖊️ink-apply-events/🧪️tests/🔬️unit/🦀️.rs:80:fn moved(block: &NoteBlockNode, x: f64, y: f64) -> NoteBlockNode {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🖊️ink-apply-events/🧪️tests/🔬️unit/🦀️.rs:82:    if let NoteBlockNode::Text { x: block_x, y: block_y, .. } = &mut moved {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🖊️ink-apply-events/🦀️.rs:16:use crate::{NoteBlockNode, NoteCamera, NoteImageAsset};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🖊️ink-apply-events/🦀️.rs:33:        block: NoteBlockNode,
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🖊️ink-apply-events/🦀️.rs:40:    UpdateBlock { block_id: String, block: NoteBlockNode },
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🖊️ink-apply-events/🦀️.rs:53:fn block_update_mutations(id: &str, before: &NoteBlockNode, after: &NoteBlockNode) -> Vec<NoteMutation> {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🖊️ink-apply-events/🦀️.rs:57:    if let (NoteBlockNode::Ink { points: before_points, stroke_width: before_width, .. }, NoteBlockNode::Ink { points: after_points, stroke_width: after_width, .. }) = (before, after) {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🖊️ink-apply-events/🦀️.rs:72:        (NoteBlockNode::Text { content: previous, font_size: previous_size, .. }, NoteBlockNode::Text { content: current, font_size: current_size, .. }) => {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🖊️ink-apply-events/🦀️.rs:80:        (NoteBlockNode::Table { rows: previous, .. }, NoteBlockNode::Table { rows: current, .. }) => {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🖊️ink-apply-events/🦀️.rs:89:        (NoteBlockNode::Math { tex: previous, .. }, NoteBlockNode::Math { tex: current, .. }) if previous != current => {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/➕️add-block/🧪️tests/🔬️unit/🦀️.rs:14:use crate::NoteBlockNode;
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/➕️add-block/🧪️tests/🔬️unit/🦀️.rs:49:        if let NoteBlockNode::Table { rows, columns, .. } = block {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🚚️move-block/🦀️.rs:6:use crate::{NoteBlockNode};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🚚️move-block/🦀️.rs:28:    let parent_id = target_id.as_ref().and_then(|id| find_block(&document.blocks, id).and_then(|entry| if matches!(entry, NoteBlockNode::Group { .. }) { Some(id.clone()) } else { None }));
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🚚️move-block/🦀️.rs:34:                NoteBlockNode::Group { children, .. } => Some(children.len()),
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧱️block/🧬️schema/🧬️mutations/🔤️change-block-font-size/🧪️tests/🔤️enlarges/🦀️.rs:10:use crate::{NoteBlockNode, NoteDiff};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧱️block/🧬️schema/🧬️mutations/🔤️change-block-font-size/🧪️tests/🔤️enlarges/🦀️.rs:114:    let NoteBlockNode::Text { font_size: before_size, content: before_content, .. } = find_block(&base.blocks, "blk-text").expect("the base text block exists") else {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧱️block/🧬️schema/🧬️mutations/🔤️change-block-font-size/🧪️tests/🔤️enlarges/🦀️.rs:118:    let NoteBlockNode::Text { font_size, content, font_weight, align, .. } = find_block(&applied.blocks, "blk-text").expect("the text block survives") else {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧱️block/🧬️schema/🧬️mutations/🔤️change-block-font-size/🔺️diff/🦀️.rs:13:    let crate::NoteBlockNode::Text { font_size, .. } = block else {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧱️block/🧬️schema/🧬️mutations/🔤️change-block-font-size/↩️inverse/🦀️.rs:12:        Some(crate::NoteBlockNode::Text { font_size, .. }) => vec![Op::from(ChangeBlockFontSize { id: payload.id.clone(), new_font_size: *font_size })],
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧱️block/🧬️schema/🧬️mutations/🧹️delete-blocks/🦀️.rs:59:pub fn removal_roots(payload: &DeleteBlocks, base: &NoteSnapshot) -> Vec<(Option<String>, usize, crate::NoteBlockNode)> {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧱️block/🧬️schema/🧬️mutations/🧹️delete-blocks/🦀️.rs:60:    let mut roots: Vec<(Option<String>, usize, crate::NoteBlockNode)> = Vec::new();
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧱️block/🧬️schema/🧬️mutations/🧹️delete-blocks/🦀️.rs:75:fn ancestor_children(block: &crate::NoteBlockNode) -> Vec<crate::NoteBlockNode> {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧱️block/🧬️schema/🧬️mutations/🧹️delete-blocks/🦀️.rs:77:        crate::NoteBlockNode::Group { children, .. } => children.clone(),
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧱️block/🧬️schema/🧬️mutations/🔖️rename-block/🧪️tests/🏷️renames/🦀️.rs:10:use crate::{NoteBlockNode, NoteDiff};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧱️block/🧬️schema/🧬️mutations/🔖️rename-block/🧪️tests/🏷️renames/🦀️.rs:117:    assert!(matches!(renamed, NoteBlockNode::Table { columns, rows, .. } if columns.len() == 2 && rows.len() == 2), "renaming must leave the table payload alone");
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧱️block/🧬️schema/🧬️mutations/🧹️delete-blocks/📦️packages/🦀️rust/🦀️.rs:9:pub use semio_s_artifact_note_note_schema::{NoteBlockNode, NoteCamera};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧱️block/🧬️schema/🧬️mutations/👥️duplicate-blocks/🦀️.rs:17:    pub blocks: Vec<crate::NoteBlockNode>,
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧱️block/🧬️schema/🧬️mutations/👥️duplicate-blocks/🦀️.rs:21:pub fn duplicate_blocks<Op>(source_ids: Vec<String>, blocks: Vec<crate::NoteBlockNode>) -> Op
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧱️block/🧬️schema/🧬️mutations/👥️duplicate-blocks/🦀️.rs:59:pub fn placements(payload: &DuplicateBlocks, base: &NoteSnapshot) -> (Vec<(Option<String>, usize, crate::NoteBlockNode)>, Vec<String>) {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧱️block/🧬️schema/🧬️mutations/📍️move-block/📦️packages/🦀️rust/🦀️.rs:9:pub use semio_s_artifact_note_note_schema::{NoteBlockNode};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧱️block/🧬️schema/🧬️mutations/👥️duplicate-blocks/🧬️schema/🔣️.json:44:        "$ref": "#/$defs/NoteBlockNode"
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧱️block/🧬️schema/🧬️mutations/👥️duplicate-blocks/🧬️schema/🔣️.json:62:    "NoteBlockNode": {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧱️block/🧬️schema/🧬️mutations/👥️duplicate-blocks/🧬️schema/🔣️.json:63:      "title": "NoteBlockNode",
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧱️block/🧬️schema/🧬️mutations/➕️create-block/🦀️.rs:16:    pub block: Box<crate::NoteBlockNode>,
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧱️block/🧬️schema/🧬️mutations/➕️create-block/🦀️.rs:22:pub fn create_block<Op>(block: crate::NoteBlockNode, parent_id: Option<String>, index: Option<usize>) -> Op
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧱️block/🧬️schema/🧬️mutations/➕️create-block/🧬️schema/🔣️.json:16:      "$ref": "#/$defs/NoteBlockNode",
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧱️block/🧬️schema/🧬️mutations/➕️create-block/🧬️schema/🔣️.json:81:    "NoteBlockNode": {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧱️block/🧬️schema/🧬️mutations/➕️create-block/🧬️schema/🔣️.json:82:      "title": "NoteBlockNode",
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧱️block/🧬️schema/🧬️mutations/📋️duplicate-block/🦀️.rs:17:    pub block: Box<crate::NoteBlockNode>,
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧱️block/🧬️schema/🧬️mutations/📋️duplicate-block/🦀️.rs:21:pub fn duplicate_block<Op>(source_id: String, block: crate::NoteBlockNode) -> Op
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧱️block/🧬️schema/🧬️mutations/📋️duplicate-block/🧬️schema/🔣️.json:39:      "$ref": "#/$defs/NoteBlockNode",
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧱️block/🧬️schema/🧬️mutations/📋️duplicate-block/🧬️schema/🔣️.json:56:    "NoteBlockNode": {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧱️block/🧬️schema/🧬️mutations/📋️duplicate-block/🧬️schema/🔣️.json:57:      "title": "NoteBlockNode",
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧱️block/🧬️schema/🧬️mutations/🔒️change-block-locked/↩️inverse/🦀️.rs:13:        crate::NoteBlockNode::Text { locked, .. }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧱️block/🧬️schema/🧬️mutations/🔒️change-block-locked/↩️inverse/🦀️.rs:14:        | crate::NoteBlockNode::Image { locked, .. }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧱️block/🧬️schema/🧬️mutations/🔒️change-block-locked/↩️inverse/🦀️.rs:15:        | crate::NoteBlockNode::Table { locked, .. }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧱️block/🧬️schema/🧬️mutations/🔒️change-block-locked/↩️inverse/🦀️.rs:16:        | crate::NoteBlockNode::Math { locked, .. }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧱️block/🧬️schema/🧬️mutations/🔒️change-block-locked/↩️inverse/🦀️.rs:17:        | crate::NoteBlockNode::Ink { locked, .. }
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧱️block/🧬️schema/🧬️mutations/🔒️change-block-locked/↩️inverse/🦀️.rs:18:        | crate::NoteBlockNode::Group { locked, .. } => *locked,
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧱️block/🧬️schema/🧬️mutations/🚚️move-block-to-container/🔺️diff/🦀️.rs:5:use crate::{NoteBlockNode, NoteDiff, NoteSnapshot};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧱️block/🧬️schema/🧬️mutations/🚚️move-block-to-container/🔺️diff/🦀️.rs:21:            Some(NoteBlockNode::Group { .. }) => {}
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/📊️table/🧬️schema/🧬️mutations/➡️insert-table-column/🧪️tests/➡️appends/🦀️.rs:10:use crate::{NoteBlockNode, NoteSnapshot};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/📊️table/🧬️schema/🧬️mutations/➡️insert-table-column/🧪️tests/➡️appends/🦀️.rs:114:    let NoteBlockNode::Table { columns: before_columns, .. } = find_block(&base.blocks, "blk-table").expect("the base table exists") else {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/📊️table/🧬️schema/🧬️mutations/➡️insert-table-column/🧪️tests/➡️appends/🦀️.rs:118:    let NoteBlockNode::Table { columns, rows, .. } = find_block(&applied.blocks, "blk-table").expect("the table survives") else {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/📊️table/🧬️schema/🧬️mutations/➡️insert-table-column/🔺️diff/🦀️.rs:5:use crate::{NoteBlockNode, NoteDiff, NoteSnapshot, NoteTableCell};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/📊️table/🧬️schema/🧬️mutations/➡️insert-table-column/🔺️diff/🦀️.rs:12:    let NoteBlockNode::Table { columns, rows, .. } = block else {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/📊️table/🧬️schema/🧬️mutations/➡️insert-table-column/↩️inverse/🦀️.rs:4:use crate::{NoteBlockNode, NoteSnapshot};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/📊️table/🧬️schema/🧬️mutations/➡️insert-table-column/↩️inverse/🦀️.rs:12:        Some(NoteBlockNode::Table { rows, .. }) if payload.cells.as_ref().is_none_or(|cells| cells.len() == rows.len()) => vec![Op::from(RemoveTableColumn { id: payload.id.clone() })],
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/📊️table/🧬️schema/🧬️mutations/✍️edit-table-cell/🦀️.rs:3:use crate::{NoteBlockNode, NoteDiff, NoteSnapshot};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/📊️table/🧬️schema/🧬️mutations/✍️edit-table-cell/🦀️.rs:23:        let NoteBlockNode::Table { columns, rows, .. } = crate::schema::find_block(&base.blocks, &self.id)? else {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/📊️table/🧬️schema/🧬️mutations/⬇️insert-table-row/🧪️tests/⬇️appends/🦀️.rs:10:use crate::{NoteBlockNode, NoteSnapshot};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/📊️table/🧬️schema/🧬️mutations/⬇️insert-table-row/🧪️tests/⬇️appends/🦀️.rs:114:    let NoteBlockNode::Table { rows: before_rows, .. } = find_block(&base.blocks, "blk-table").expect("the base table exists") else {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/📊️table/🧬️schema/🧬️mutations/⬇️insert-table-row/🧪️tests/⬇️appends/🦀️.rs:118:    let NoteBlockNode::Table { columns, rows, .. } = find_block(&applied.blocks, "blk-table").expect("the table survives") else {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/📊️table/🧬️schema/🧬️mutations/⬇️insert-table-row/↩️inverse/🦀️.rs:4:use crate::{NoteBlockNode, NoteSnapshot};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/📊️table/🧬️schema/🧬️mutations/⬇️insert-table-row/↩️inverse/🦀️.rs:12:        Some(NoteBlockNode::Table { columns, .. }) if payload.cells.as_ref().is_none_or(|cells| cells.len() == columns.len()) => vec![Op::from(RemoveTableRow { id: payload.id.clone() })],
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/📊️table/🧬️schema/🧬️mutations/⬇️insert-table-row/🔺️diff/🦀️.rs:5:use crate::{NoteBlockNode, NoteDiff, NoteSnapshot, NoteTableCell};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/📊️table/🧬️schema/🧬️mutations/⬇️insert-table-row/🔺️diff/🦀️.rs:12:    let NoteBlockNode::Table { columns, rows, .. } = block else {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/📊️table/🧬️schema/🧬️mutations/⬇️insert-table-row/📦️packages/🦀️rust/🦀️.rs:9:pub use semio_s_artifact_note_note_schema::{NOTE_DOCUMENT_SCHEMA, NoteBlockNode, NoteTableCell};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/📊️table/🧬️schema/🧬️mutations/⬆️remove-table-row/🔺️diff/🦀️.rs:5:use crate::{NoteBlockNode, NoteDiff, NoteSnapshot};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/📊️table/🧬️schema/🧬️mutations/⬆️remove-table-row/🔺️diff/🦀️.rs:12:    let NoteBlockNode::Table { rows, .. } = block else {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/📊️table/🧬️schema/🧬️mutations/⬆️remove-table-row/🧪️tests/⬆️drops/🦀️.rs:10:use crate::{NoteBlockNode, NoteSnapshot};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/📊️table/🧬️schema/🧬️mutations/⬆️remove-table-row/🧪️tests/⬆️drops/🦀️.rs:114:    let NoteBlockNode::Table { rows: before_rows, .. } = find_block(&base.blocks, "blk-table").expect("the base table exists") else {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/📊️table/🧬️schema/🧬️mutations/⬆️remove-table-row/🧪️tests/⬆️drops/🦀️.rs:118:    let NoteBlockNode::Table { columns, rows, .. } = find_block(&applied.blocks, "blk-table").expect("the table survives") else {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/📊️table/🧬️schema/🧬️mutations/⬆️remove-table-row/↩️inverse/🦀️.rs:4:use crate::{NoteBlockNode, NoteSnapshot};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/📊️table/🧬️schema/🧬️mutations/⬆️remove-table-row/↩️inverse/🦀️.rs:12:        Some(NoteBlockNode::Table { rows, .. }) if rows.len() > 1 => vec![Op::from(InsertTableRow { id: payload.id.clone(), cells: rows.last().cloned() })],
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/📊️table/🧬️schema/🧬️mutations/⬅️remove-table-column/🧪️tests/⬅️drops/🦀️.rs:10:use crate::{NoteBlockNode, NoteSnapshot};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/📊️table/🧬️schema/🧬️mutations/⬅️remove-table-column/🧪️tests/⬅️drops/🦀️.rs:114:    let NoteBlockNode::Table { columns: before_columns, .. } = find_block(&base.blocks, "blk-table").expect("the base table exists") else {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/📊️table/🧬️schema/🧬️mutations/⬅️remove-table-column/🧪️tests/⬅️drops/🦀️.rs:118:    let NoteBlockNode::Table { columns, rows, .. } = find_block(&applied.blocks, "blk-table").expect("the table survives") else {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/📊️table/🧬️schema/🧬️mutations/⬅️remove-table-column/↩️inverse/🦀️.rs:4:use crate::{NoteBlockNode, NoteSnapshot};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/📊️table/🧬️schema/🧬️mutations/⬅️remove-table-column/↩️inverse/🦀️.rs:12:        Some(NoteBlockNode::Table { columns, rows, .. }) if columns.len() > 1 => vec![Op::from(InsertTableColumn {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/📊️table/🧬️schema/🧬️mutations/⬅️remove-table-column/🔺️diff/🦀️.rs:5:use crate::{NoteBlockNode, NoteDiff, NoteSnapshot};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/📊️table/🧬️schema/🧬️mutations/⬅️remove-table-column/🔺️diff/🦀️.rs:12:    let NoteBlockNode::Table { columns, rows, .. } = block else {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🖼️asset/🧬️schema/🧬️mutations/🆕️create-asset/📦️packages/🦀️rust/🦀️.rs:9:pub use semio_s_artifact_note_note_schema::{NoteBlockNode, NoteImageAsset};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🎨️canvas/🧬️schema/🧬️mutations/👁️change-grid-visible/🧪️tests/🙈️hides/📦️packages/🦀️rust/🦀️.rs:13:pub use semio_s_artifact_note_note_schema::{NOTE_DOCUMENT_SCHEMA, NoteBlockNode, NoteCamera, NoteImageAsset, NoteTextParagraph, NoteTextRun};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧮️math/🧬️schema/🧬️mutations/🧮️edit-block-math/🧪️tests/📐️replaces/🦀️.rs:10:use crate::{NoteBlockNode, NoteSnapshot};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧮️math/🧬️schema/🧬️mutations/🧮️edit-block-math/🧪️tests/📐️replaces/🦀️.rs:114:    let NoteBlockNode::Math { tex: before_tex, .. } = find_block(&base.blocks, "blk-math").expect("the base math block exists") else {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧮️math/🧬️schema/🧬️mutations/🧮️edit-block-math/🧪️tests/📐️replaces/🦀️.rs:118:    let NoteBlockNode::Math { tex, display_mode, .. } = find_block(&applied.blocks, "blk-math").expect("the math block survives") else {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧮️math/🧬️schema/🧬️mutations/🧮️edit-block-math/↩️inverse/🦀️.rs:12:        Some(crate::NoteBlockNode::Math { tex, .. }) => vec![Op::from(EditBlockMath { id: payload.id.clone(), new_tex: tex.clone() })],
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🧮️math/🧬️schema/🧬️mutations/🧮️edit-block-math/🔺️diff/🦀️.rs:13:    let crate::NoteBlockNode::Math { tex, .. } = block else {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🖋️ink/🧬️schema/🧬️mutations/🖊️change-block-ink-width/🧪️tests/🖊️thickens/🦀️.rs:10:use crate::{NoteBlockNode, NoteSnapshot};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🖋️ink/🧬️schema/🧬️mutations/🖊️change-block-ink-width/🧪️tests/🖊️thickens/🦀️.rs:114:    let NoteBlockNode::Ink { stroke_width: before_width, points: before_points, .. } = find_block(&base.blocks, "blk-ink").expect("the base ink block exists") else {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🖋️ink/🧬️schema/🧬️mutations/🖊️change-block-ink-width/🧪️tests/🖊️thickens/🦀️.rs:118:    let NoteBlockNode::Ink { stroke_width, points, color, .. } = find_block(&applied.blocks, "blk-ink").expect("the ink block survives") else {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🖋️ink/🧬️schema/🧬️mutations/🖊️change-block-ink-width/🔺️diff/🦀️.rs:13:    let crate::NoteBlockNode::Ink { stroke_width, .. } = block else {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🖋️ink/🧬️schema/🧬️mutations/🖊️change-block-ink-width/↩️inverse/🦀️.rs:12:        Some(crate::NoteBlockNode::Ink { stroke_width, .. }) => vec![Op::from(ChangeBlockInkWidth { id: payload.id.clone(), new_stroke_width: *stroke_width })],
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🖋️ink/🧬️schema/🧬️mutations/✏️change-pencil-width/🧪️tests/✏️thickens-pencil/🦀️.rs:10:use crate::{NoteBlockNode, NoteSnapshot};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🖋️ink/🧬️schema/🧬️mutations/✏️change-pencil-width/🧪️tests/✏️thickens-pencil/🦀️.rs:116:    let NoteBlockNode::Ink { stroke_width, .. } = find_block(&applied.blocks, "blk-ink").expect("the document still carries its ink block") else {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🖋️ink/🧬️schema/🧬️mutations/🎨️edit-block-ink-stroke/↩️inverse/🦀️.rs:12:        Some(crate::NoteBlockNode::Ink { points, x, y, width, height, .. }) => {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🖋️ink/🧬️schema/🧬️mutations/🎨️edit-block-ink-stroke/🔺️diff/🦀️.rs:13:    let crate::NoteBlockNode::Ink { points, x, y, width, height, .. } = block else {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🖋️ink/🧬️schema/🧬️mutations/🎨️edit-block-ink-stroke/🧪️tests/🎨️redraws/🦀️.rs:10:use crate::{NoteBlockNode, NoteSnapshot};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🖋️ink/🧬️schema/🧬️mutations/🎨️edit-block-ink-stroke/🧪️tests/🎨️redraws/🦀️.rs:114:    let NoteBlockNode::Ink { points: before_points, .. } = find_block(&base.blocks, "blk-ink").expect("the base ink block exists") else {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/🖋️ink/🧬️schema/🧬️mutations/🎨️edit-block-ink-stroke/🧪️tests/🎨️redraws/🦀️.rs:118:    let NoteBlockNode::Ink { points, stroke_width, .. } = find_block(&applied.blocks, "blk-ink").expect("the ink block survives") else {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/📦️packages/🦀️rust/🦀️.rs:10:pub use semio_s_artifact_note_note_schema::{NoteBlockNode, NoteImageAsset, NoteTableCell, NoteTextChild, NoteTextParagraph, note_block_text, note_text_child_record};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/📝️text/🧬️schema/🧬️mutations/📝️edit-block-text/🧪️tests/📝️replaces/🦀️.rs:10:use crate::{NoteBlockNode, NoteSnapshot};
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/📝️text/🧬️schema/🧬️mutations/📝️edit-block-text/🧪️tests/📝️replaces/🦀️.rs:114:    let NoteBlockNode::Text { content: before_content, .. } = find_block(&base.blocks, "blk-text").expect("the base text block exists") else {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/📝️text/🧬️schema/🧬️mutations/📝️edit-block-text/🧪️tests/📝️replaces/🦀️.rs:117:    let NoteBlockNode::Text { content, font_size, .. } = find_block(&applied.blocks, "blk-text").expect("the text block survives") else {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/📝️text/🧬️schema/🧬️mutations/📝️edit-block-text/🔺️diff/🦀️.rs:13:    if !matches!(block, crate::NoteBlockNode::Text { .. }) {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/📝️text/🧬️schema/🧬️mutations/📝️edit-block-text/↩️inverse/🦀️.rs:12:        Some(crate::NoteBlockNode::Text { content, .. }) => {
🗿️artifacts/🗒️note/🏅️standards/🔖️1/📦️packages/🦀️rust/🦀️.rs:13:pub use semio_s_artifact_note_note_schema::{NOTE_DOCUMENT_SCHEMA, NoteBlockNode, NoteCamera, NoteImageAsset, NoteTableCell, NoteTextParagraph, NoteTextRun, note_block_text, note_text_child_record};
```

Files containing NoteBlockNode: 104
Matches: 438
Drift note: the first scan during this audit counted 103 files and 424 matches; the final scan above counts 104 files and 438 matches. The shared worktree changed while the audit ran, so the counts above are the final ones. Re-run the grep before acting on this list.
