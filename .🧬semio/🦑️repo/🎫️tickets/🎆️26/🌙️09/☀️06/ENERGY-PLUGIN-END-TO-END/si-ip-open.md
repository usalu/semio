# SI/IP: what still shows SI only (2026-12-23)

State: row 15 (`wave-b.md`) is unmounted, so today everything shows SI. The sites below stay SI **after** row 15 is mounted as written, except section 2.

`S` = `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any`, `E` = `S/✏️editor`, `W` = `E/🎭️modes/✏️edit/🪟️windows`, `M` = `✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine`.
Effort: S under half a day, M one to two days, L more (framework work).

The IP inspector says: "Messages and command forms stay in SI units." / "Meldungen und Befehlsformulare bleiben in SI-Einheiten."

## 1. Not covered by any plan

| Where (file:line) | Shows | Needs | Effort |
| --- | --- | --- | --- |
| `W/🧊️model/🎬️actions/🦀️.rs:28,31,42,52-57,67,75` | palette forms: points, draw height, zone, window (m) | a unit-aware number argument in the framework (label symbol, value converted on admission) | L, shared by all forms |
| `W/🧊️model/🎬️actions/🗺️arrange/🦀️.rs:12,38,46,54` | offsets, mirror line (m) | same | S after the framework |
| `W/📊️zones/🦀️.rs:34` | create-zone volume (m³) | same | S after the framework |
| `E/🎮️commands/🦀️.rs:831,832,842` | throttle ranges (K), elevation (m) | same | S after the framework |
| `E/🟦️.ts` and native mutation forms from `S/🧬️schema/🧬️mutations/**/🧬️schema/🔣️.json` (`x-semio-ui` `unit`/`displayUnit`) | every generated command form | the form renderer converts from the schema unit; `NumberStepperProps.display_factor` has no offset, so °F needs one | L |
| `S/🧬️schema/🧬️mutations/📍️site/{⛰️change-elevation,⛏️change-ground-deep,🌡️change-ground-building,🌱️change-ground-shallow}/🧊️reference/🦀️.rs:15` | history labels, m and °C | labels built from a number and a dimension, formatted by the reader's preference (`label()` has no config) | L |
| same folder: `🔍️glazing/{🖼️change-frame-conductance,🧷️change-divider-conductance,🌐️change-u-value}`, `🏡️zone/🧊️change-volume`, `🛋️space/🧮️change-floor-area`, `🪟️fenestration/{🟥️change-area,⬆️change-height,⬇️change-sill-height}`, `⛱️shading-device/{🎩️change-overhang-offset,🐬️change-fin-depth,🐋️change-fin-offset,🧢️change-overhang-depth}` (`🧊️reference/🦀️.rs:12`) | history labels with SI symbols | same | included |
| other `change-*` labels that print a bare number | history labels, SI value without a symbol | same | included |
| `W/🧊️model/🧵️gestures/🏗️building/🦀️.rs:136` | refusal "between 0.1 m and 1000 m" | refusals carry numbers with a dimension; `localized` gets the unit system | M |
| `S/🧵️simulation-session/🦀️.rs:280,284` | weather step reasons: elevation (m), °C, kWh/m² | reason arguments carry a dimension; the framework formats them | L |
| `S/🧵️simulation-session/🦀️.rs:282,283`, `S/🧵️simulation-session/🌦️weather/📚️sources/🦀️.rs:59,60` | design conditions "-10 °C", "35 °C" in fixed text | one text per system | S |
| `W/📈️results/🦀️.rs:479-485` | factor inputs "g CO2e/kWh" (`kWh/kWh` needs nothing) | `Dimension::EmissionFactor` in label, shown value and `held` | S |
| `E/📊️results/📑️report/🦀️.rs:236` (`factor_sources_table`) | factor values g CO2e/kWh | `Measure` instead of `locale` | S |
| `S/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📰️xml/🔖️1.0/🌿️gbxml/🦀️.rs:194,733` | import notices (W/m²K, W) | notices carry numbers with a dimension | M |
| `E/📌️panels/🔍️inspection/📈️schedule-profile/🦀️.rs` (row 10, unmounted) | temperature schedules read as °C numbers without a symbol | derive the dimension from the schedule's use or limits, then `Measure` | M |
| `M/🧾️results/📒️ledger/🎯️setpoint-band/🦀️.rs:15` (rows 5/7, unmounted) | "more than 0.2 K" | one text per system | S |
| `M/🧾️results/📒️ledger/📐️sizing-basis/🦀️.rs:150,152` (unmounted) | design loads [W] | `Dimension::Capacity` where the rows are rendered | S |
| `M/⚠️faults/🎯️parameters/🦀️.rs:106`, `M/🚿️shw/🔥️mixed-storage/🦀️.rs:159-171`, `M/❄️refrigeration/🗜️compressor-system/🦀️.rs:126-137`, `M/🫧️airflow_network/🕸️multizone/🦀️.rs:360-365` (unmounted, no editor shows them yet) | parameter labels and range refusals | dimension per parameter instead of a symbol in the text | M when they get a UI |

Engine coverage findings (`M/🌰️kernel/🧾️coverage/🦀️.rs:86`) quote no figures; nothing to convert.

## 2. Covered by the row 15 notes, SI until those parts are mounted

| Where (file:line) | Note step | Effort |
| --- | --- | --- |
| `E/📌️panels/🔍️inspection/🦀️.rs:352-602,698,760` | B.2 | M |
| `E/📌️panels/🔍️inspection/🗂️entities/🦀️.rs:56,316` | B.3 | M |
| `E/📌️panels/🗿️artifact/🦀️.rs:120-156` (`140`, `156`: m, W/mK; not named in B.4) | B.4 | S |
| `W/📊️zones/🦀️.rs:66,67` | B.5 | S |
| `W/⚡️simulation/🦀️.rs:188-204` (`201`: elevation, not named in B.6), `374` (kWh counter, not named) | B.6 | S |
| `E/📊️results/🦀️.rs:163-178`, `🔎️indexed/🦀️.rs:31`, `🗓️monthly/🦀️.rs:82` (3D legend) | B.6 | S |
| `E/📊️results/📑️report/🦀️.rs:150-768`, `W/📈️results/🦀️.rs` charts and exports | C.1, C.2 | M |
| `E/📊️results/🆚️parametric/🦀️.rs`, `S/🧵️simulation-session/🎛️variation/🦀️.rs:62-72` (parameter units, typed values) | C.3 (no detail yet) | M |

## 3. SI on purpose

Model, mutations, history values, IDF/epJSON/gbXML/semio exports, agent commands without `unit`, and electric figures (grid, generation, battery, prices per kWh/kW).
