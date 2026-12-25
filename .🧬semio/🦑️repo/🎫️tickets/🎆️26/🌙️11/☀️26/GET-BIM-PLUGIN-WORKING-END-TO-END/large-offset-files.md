# Files under `🚪️io` and underlay code touched for large coordinates (2026-12-23)

Copy `~/.frz/features1223-r1`. Paths are under `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/`. Unit and angle-unit handling is **not** changed and will not be.

**Already there: the "DXF underlay was re-centred" notice.** `bim.underlay.imported-far[-full]` (with `-georeference-created` and `-georeference-aligned`) in the underlay plan, the editor notices and the fault labels. A second such notice would duplicate it.

## Edited

- `🚪️io/📥️import/🏗️ifc/🏛️spatial/🦀️.rs` — site placement and `IfcMapConversion` into `Site.georeference`, default building frame, notes
- `🚪️io/📥️import/🏗️ifc/🧪️tests/🔬️unit/🦀️.rs` — one test appended
- `🚪️io/📤️export/🗒️notes/🦀️.rs` — `site-offset-georeferenced`, `georeference-unnamed`, `site-offset-dropped` (EN/DE)
- `🚪️io/📄️natural-file/🦀️.rs` — informational notes not counted as "not imported"
- `🚪️io/📥️import/🖇️underlay/📋️plan/🦀️.rs` — `placement`, `Map`, `PLACED_NOTICES`, replacement keeps map coordinates
- `🚪️io/📥️import/🖇️underlay/🧪️tests/🔬️unit/🦀️.rs` — two tests appended
- `🚪️io/📤️export/🎨️svg/✒️path/🦀️.rs` — `ring_area` from the ring's origin
- `🚪️io/📤️export/🌿️gbxml/📐️geometry/🦀️.rs` — area vector from the first corner
- `✏️editor/🎮️commands/🖇️underlays/🦀️.rs` — stream picks the placed notice
- `✏️editor/🎮️commands/🖇️underlays/📢️notices/🦀️.rs` — six notices
- `✏️editor/🗣️terminology/⚠️fault-and-utility-labels/🦀️.rs` — four labels
- `✏️editor/🧪️tests/🖇️underlays/🦀️.rs` — covers `PLACED_NOTICES`
- `👁️viewer/📦️packages/🦀️rust/Cargo.toml` — georeference dependency

## Will edit

Nothing further under `🚪️io` or underlay code.
