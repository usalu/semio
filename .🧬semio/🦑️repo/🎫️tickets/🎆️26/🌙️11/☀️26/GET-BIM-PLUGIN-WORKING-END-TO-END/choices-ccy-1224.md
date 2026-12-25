# 🎛️ Choice arguments of the BIM editor (ccy-choices, 2026-12-24)

Changes are in `~/.frz/ccy-choices` only. Covers the three size L "free text instead of choice" rows of `audit-commands-ccy-1224.md`. No cargo, no build: **the Rust and TSX are not compiled**.

## Mechanism

The same as types and storeys: an `ArgSchema::Reference` argument answered by the `semio.argument-options` document query. No new schema type.

Neutral extension, needed for dependent choices:

- A reference kind with a `:` asks a value list, not entities. `{argument}` in it is filled by the host with that argument of the form; `{argument+}` falls back to the live selection (`argumentKinds` in `📝️staged-args/🗂️picks/🟦️.ts`).
- An answer page `{"rows":[],"next":null,"free":true}` says "typed": the host draws a text input (new names, measures, formulas).
- For value kinds the host clears a picked value that left the list and hides "use current selection". An empty id (for example "Reader's language") is a selectable item.
- `StagedArgContextV1.values` carries the form's values (action pane and command palette). Dialogs do not pass them.

## Files

- Lists: `✏️editor/📋️manifest/🗂️picks/🎛️choices/🦀️.rs` (all kinds, EN and DE), dispatched from `picks::answer`.
- Declarations: `✏️editor/📋️manifest/🦀️.rs`, `🎮️commands/🖇️underlays/📋️arguments/🦀️.rs`.
- `🔀️args-bridge`: `setField` value defaults to empty (it is no longer required).
- Labels: `pick_*` rows in `🎮️command-and-argument-labels`.
- Shell crate `Cargo.toml`: six path dependencies added (formula, hatch, ramp-runs, schema, viewer, wall-layout).
- Host: `📝️staged-args/🟦️.tsx`, `🗂️picks/🟦️.ts` (+ tests and fixtures), `🪟️window-panes/🟦️.tsx`, `🎛️command-registry/🟦️.tsx`.
- Laws: `✏️editor/🧪️tests/🎛️choices/🦀️.rs`, registered in `🔖️1/📦️packages/🦀️rust/🪞️mirror/🦀️.rs`.

## Commands covered

`setField`, `setView`, `setToolOption`, `editFamily`, `editSchedule`, `setGraphic`, `viewTemplate`, `viewFilter`, `drawingStyle`, `viewClash`, `editTemplate`, `editClassification`, `setOverride`, `removeProperty`, `toggleUnderlayLayer`.

## What stays typed, and limits

- Typed: new names and codes, titles, numbers, formulas, colours, dash patterns, filter rules.
- `setField` values that are lists or compound text stay typed (zones, usages, elements, storeys, profiles, tops, paper, outlines, roof shape, stair flight), also where a list names existing entities. A multi-value control would be a further change.
- `setField` also takes type names and keynote codes when typed by a caller; the list offers the ids.
- `viewFilter` categories: each choice is the whole comma list with one category added or removed.
- `setView` offers the fields of all window kinds; the command refuses a field of another window than the addressed one. The query does not know the window.
- `toggleUnderlayLayer` with no underlay picked or selected lists layers only if the model has exactly one underlay; the command would take the topmost one of the window.
- Agents reading the app manifest see these arguments as references, not as enumerations.

## Verification

- Run: `argumentKinds`, the answer parsing and the typed answer with node on the pick fixtures: pass.
- Not run: the Rust laws, the existing Rust tests, the bun and vitest host tests (bun is not on the PATH).

## Second reading (2026-12-24, static only)

Fixed in `ccy-choices`:

- `🎛️choices/🦀️.rs` imported `UnderlayContent` from the snapshot crate, where it is only a private import. It now comes from the schema values.
- The family slot list moved a borrow of a closure argument out of `flat_map` (would not borrow-check). It is now a `move` closure.
- The shell `testkit` feature named `…-hatch/testkit`, which does not exist and would fail manifest resolution. Removed.
- `setView` now offers only the fields of the addressed window in the Actions rail: the host fills `{@window}` with the window kind (`windowActionPaneNode` → `WindowActionPane` → form values). This replaces the limit listed above. The law checks every window's list against the command.

Checked: the six dependencies belong to the BIM editor's shell crate, not the framework shell, so the framework gains no plugin dependency; none of the six depends back on the shell crate. The changed `.rs` files parse with rustfmt.

Still open:

- The command palette has no window kind for its form, so there `setView` still offers every field.
- `Cargo.lock` was not regenerated for the six dependencies; a `--locked` build needs that first.
- TSX is not type-checked and the Rust is not compiled.
