# UX gap audit: energy editor against OpenStudio and DesignBuilder

Date 2026-12-23. Method: source reading by two Haiku 5.5 agents, spot checks by energy-browser (copy, doors, sizing tables, multi-select). Nothing was run or compiled.

`E` = `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`, `S` = the sibling `🧵️simulation-session`.

## Ranked

| # | A user expects | Evidence in our source | Proposal (owner) | Size |
| --- | --- | --- | --- | --- |
| 1 | Import an EPW and it is used | Import only creates an artifact; the user pastes its address (`E/…/🪟️windows/⚡️simulation/🦀️.rs`, weather report "Left out") | Bind the imported artifact to `weatherLink` and show the station summary at once (editor) | M |
| 2 | Copy, array, mirror zones; build storeys from one floor | No copy, duplicate, rotate or mirror command anywhere in `E`; window tools are select, draw zone, draw window (`🧵️gestures/🖱️session`) | `copy-zone` with dx, dy, dz, count, as one mutation batch (editor) | M |
| 3 | Select several zones and set a value once | `render_rows` edits only the first resolvable id (`E/📌️panels/🔍️inspection/🦀️.rs`, `find_map`), others are only listed | Apply field edits to all selected ids of the same family (editor) | M |
| 4 | Doors | No door family in the entity catalogue; openings are windows only | Door as a fenestration type with opaque construction (editor, engine) | L |
| 5 | Sizing summary: peak loads per zone, design days | `SizingTables` exist in the engine, no editor file reads them; run uses `SizingConfig::default()` | "Sizing" section in the results window (editor, engine publishes) | M |
| 6 | A list of run warnings with the objects | Only a finding count and the ignored-content section; `Results.diagnostics` is dropped from the run output | Findings table with selectable entities (editor) | M |
| 7 | Unmet hours = hours outside setpoint | Counts load left undelivered above 1 W (`E/📊️results/📑️report`) | Add the setpoint-deviation count, label both (editor, engine) | S |
| 8 | Plan view and top-down drawing | Orbit camera only (`🧊️model/🎚️config`) | `view-plan` action setting a top-down pose (editor) | S |
| 9 | Space type / template: loads, schedules, setpoints at once | Library inserts single items; 1 HVAC item | "Space type" and HVAC library bundles (editor) | S–M |
| 10 | See a schedule's daily profile | Schedules are picked by id; no chart in the inspector | Profile chart with the existing chart kit (editor) | S |
| 11 | Hover a chart to read a value | Chart kit has no hover (`🪟️window-kits/📈️chart`) | Value readout in the kit (framework) | M |
| 12 | Parametric runs / design options | Only comparison of kept runs | Run set over the existing run job (editor) | L |
| 13 | Colour the 3D model by month | No time selection in the 3D window (results report "Not done") | Monthly per-surface snapshots (editor) | M |
| 14 | Hide / isolate zones | No visibility state | Window config flag (editor) | S |
| 15 | IP units | Labels hard-coded SI | Display-unit preference (editor) | L |
| 16 | Guidance on an empty model | Canonical empty model, no hint | Status hint / empty-state actions "Draw zone", "Load example" (editor) | S |
| 17 | Measure tool, U-value preview before commit, adaptive comfort, PDF | None present; U-value refreshes after commit | Later | — |

## Present but hard to find

- Layer reordering: `moveLayerUp`/`moveLayerDown` exist in `E/🔍️inspector`, the panel rows offer only Pick and Remove.
- Site (latitude, longitude, north axis): command `set-site`, key `mod+shift+g`.
- Surface azimuth and tilt are read-only; window overhang is editable only in the inspector.

## Already covered

Monthly end use and electricity charts, zone temperatures, load duration curve, zone heat balance, peaks, comfort and unmet hours per zone, 3D colour ramp with legend, run comparison, CSV and HTML export, starter library.
