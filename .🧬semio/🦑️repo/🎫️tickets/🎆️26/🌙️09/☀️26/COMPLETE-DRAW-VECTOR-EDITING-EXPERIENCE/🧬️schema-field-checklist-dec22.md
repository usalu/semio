# 🧬️ Places a drawing schema field touches (read-only survey, 2026-12-22)

Paths are relative to `S` of the feature brief. Line numbers drift: search by the named symbol. Nothing here was built or run.

## Optional record field (pattern: `StrokeStyle.dash`)
1. `🧬️schema/🦀️.rs`: the struct, `skip_serializing_if`; every literal constructor (`grep "StrokeStyle {"`).
2. Hand-maintained schemas: `🧬️schema/{🔣️.json,🔗️.graphql,🛰️.proto,🟦️.ts}` (type and owned guard) and their mirrors in `🧬️schema/🧬️mutations/`; inline type in `✏️editor/🎮️commands/➕️add-layer/🟦️.ts`.
3. Validation: `🧬️schema/✅️validation/{🦀️.rs,🟦️.ts,🧪️.json}` and its oracle.
4. Rendering: `🧬️schema/🎬️scene/🎨️paint`, `🧬️schema/🧮️geometry/{🎯️picking/🎨️paint,📷️raster}` (the miter limit is hard-coded to 4 in all of them), each with a TS twin.
5. Export and import: svg and pdf writers under `🚪️io/📤️export/🧵️serializers/🗿️artifacts`, svg reader under `🚪️io/📥️import/🧩️deserializers`.
6. Text: `🚪️io/📝️text/📸️snapshot/{🅰️.g4,🔤️.ebnf,📖️.grammar.semio}`, `🚪️io/📝️text/🧬️mutations/🅰️.g4`.
7. SQLite: `🚪️io/🪶️sqlite/📸️snapshot/{🗄️.sql,🗄️.sql.d.ts,🦀️.rs,🟦️.ts}`; new tables also change the closed `TABLES` length.
8. Editor: properties panel, clipboard encode and decode, terminology EN/DE, manifest field list.

## Patchable layer field (pattern: `strokeCap`)
`🧬️schema/🧬️mutations/🦀️.rs` (validator match and operation match), `🎛️field-patch/🧬️schema/🔣️.json`, field-patch fixtures, unit list in `🧬️mutations/🧪️tests/🔬️unit`, then the editor wiring above.

## New shape kind (pattern: `polygon`)
All of the above plus `DRAWING_SHAPE_KINDS`, `flattened_layer_body_tree!`, layer factories, shape coordinates, vector, scene prepare, conversion, SQLite tables, layers and catalogue panels.

## Unverified
Binary codec, clipboard decode, apply-delta and retained internals, host digest and footprint (`D/🔨️modules/🏠️host/🧰️owned`), the sibling `🎨️style` subset. No generator was found for the hand-maintained schema files.
