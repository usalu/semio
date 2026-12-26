# pkg B (ccy 1225): row 8b, right-turning U stair

Edited only in `/Users/ueli/.frz/ccy-pB`, plugin `✏️s/🔌️plugins/🏙️bim`. Paths below are relative to `🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`. **Nothing was compiled or run in Rust or TypeScript** (no cargo, no builds).

## Schema
`StairFlight::UTurn { gap, turn: Turn }`, `turn` required. Mirrored in: snapshot Rust, `🧬️schema/{🔣️.json,🟦️.ts (type and guard),🛰️.proto (field 2),🔗️.graphql}`, SQLite `🗄️.sql`, `🗄️schema/{🟦️.ts,🔢️scalar/🦀️.rs}`, `📏️cells/🦀️.rs`, `📸️snapshot/🟦️.ts`. The `turn` column already existed. Its order in the row is split, turn, gap. Diff, patch, mutation and inverse carry the whole flight value, so they needed no change.

## Behaviour
- Layout (`stair-runs`): second flight, landing centre and direction (`direction ± π`) follow the side.
- Winders: the side was fixed at 1.0 and now follows `turn`.
- Mirroring: a U stair is no longer refused, its turn flips. `modify::map::stair` now returns `Stair` (was `Option`). Rotate and copy keep the turn.
- Editor: the tool's turn option and mirror key apply to U stairs. The turn property reads and writes U stairs. A shape change between L and U keeps the side. The flight text is now `u-turn <gap> left|right`. Existing EN/DE labels cover it, so no label edits.
- Solids, plan linework and arrows, rail hosts, quantities and headroom work from the run geometry and needed no code change.
- IFC: the export type stays `HALF_TURN_STAIR` / `HALF_WINDING_STAIR` (the enum has no hand). The authored record round-trips `turn`. A foreign IFC stair still imports as straight, as before.

## Fixtures and tests
- All literals and fixtures gained `turn`, including the record embedded in three `.ifc` files (hand-edited to match the exporter's field order).
- `mirror-elements/🚧️fixed-hand-stair` (rejected) became `🪞️flips-a-u-stair` (applied), and `🔮️oracles/🔣️.json` was updated.
- Right-turn cases: winder stair-run (`u-right-6`), two winder fans, gesture (mirror key), `s-uturn-deep` in the flights table, one SQLite case per fixture file.
- Winder oracle gained a left/right reflection law.
- New Rust mirror laws: stair solids (landing and winders) and hosted rail paths. Extended: stair-runs unit test, completeness test.

## Checked
- `🐚️winders/🧪️tests/🐍️.py`: 9 cases, 0 failures (stdlib clipping, Shapely is not installed).
- `🪜️stair-runs/🧪️tests/🐍️.py`: 7 runs ok.
- All plugin-subset JSON parses.

## Not checked
- The `🛤️infer-bim-1-stair-runs` oracle needs Shapely. The three changed table values were compared using its own `table()` with Shapely stubbed, so its geometry audit did not run.
- The `🏙️mutate-model-1-any` oracle (no `deepdiff`) and JSON-schema validation (no `jsonschema`) did not run.
- `rustfmt --check` reports diffs across the touched files (import order, long lines). The ones inspected are pre-existing style, and nothing was reformatted.
