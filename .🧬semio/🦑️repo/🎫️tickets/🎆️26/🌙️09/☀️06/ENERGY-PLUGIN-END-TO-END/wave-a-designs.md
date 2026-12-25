# Wave A designs (2026-12-23, ~19:35; design only, nothing compiled or run)

`E` = `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`. Re-read every file before editing; others work in them.

## 0. Prerequisite: pending registry wiring

`E/🎮️commands/🦀️.rs` (mtime 14:43) does not yet define verbs that other files already use: the gesture verbs (`GesturePoint`, `DrawZone`, `MatchZones`, …, used by `🧵️gesture-reduce` and `🧊️model/🎬️actions`), `SET_RESULTS_VIEW_ACTION_ID` / `KEEP_RESULTS_RUN_ACTION_ID` (results window), `CREATE_ENTITY_ACTION_ID` / `SET_ENTITY_FIELD_ACTION_ID` / `INSERT_LIBRARY_ITEM_ACTION_ID` (inspector). `create_energy_model_editor` adds no `results_window::definition()` and nothing applies `model_window::actions::KEYBINDINGS`. Land this first; wave A registry edits go on top.

## New-command checklist (traced from `set-site`)

| # | File | Edit |
| --- | --- | --- |
| 1 | `E/🎮️commands/🦀️.rs` | `*_ACTION_ID` const; `ENERGY_MODEL_AUTHORED_TOOL_IDS` (order = enum order); `…DOCUMENT_TOOL_IDS` only if it writes the document; `…DESTRUCTIVE_ACTION_IDS` if it discards content; enum variant with `#[dsl(key)]`, appended LAST (binary ordinal); `action_id()` arm; `args_bridge::command_from_action` arm |
| 2 | same file, or `🎭️modes/✏️edit/🦀️.rs::window_shared_command_definitions` | `CommandDefinition` with `LocalizedLabel::native(en, de)` and args |
| 3 | `E/🧮️reduce-and-helpers/🦀️.rs` | `reduce` arm; window-config verbs go in a `camera_emit`-like function called by BOTH `handle` (`🖥️editor-impl`) and `energy_model_reduce` (`🎛️retained-commands`) |
| 4 | `E/🎛️retained-commands/🦀️.rs::energy_publication_contracts` | lane, if not `Artifact` |
| 5 | `E/📚️examples-and-manifest/🦀️.rs` | `.action_describe(id, en/de)`, `.keybinding(keys, id)` (classification follows the roster) |
| 6 | `E/🟦️.ts` | `ENERGY_MODEL_AUTHORED_TOOL_IDS`; exclude non-document verbs in `ENERGY_MODEL_AUTHORED_DOCUMENT_TOOL_IDS` |
| 7 | `E/🎭️modes/✏️edit/🪟️windows/🌳️structure/🟦️.ts` | `ENERGY_MODEL_STRUCTURE_ACTIONS` label row |
| 8 | `E/🧪️tests/🔬️unit/🧰️definition-and-vocabulary-laws/🦀️.rs` | lane `match` arm (roster, codec, chord and command-resolution laws then cover it) |

Only the items in rows 8 and 14 add verbs.

## Parallel groups (disjoint files)

| Group | Items | Owns |
| --- | --- | --- |
| A: commands and reducer | 3, verbs of 8 and 14, section 0 | `🎮️commands`, `🧮️reduce-and-helpers`, `🎛️retained-commands`, `🖥️editor-impl`, `📚️examples-and-manifest`, `🟦️.ts`, `structure/🟦️.ts`, `🧪️tests` |
| B: 3D window | 8 pose, 14 state and scene, 16 status line | `🎭️modes/✏️edit/🪟️windows/🧊️model/**` |
| C: inspector | 10, layer rows, site, 16 empty section, 3 header | `📌️panels/🔍️inspection/**`, `📌️panels/📦️packages` |
| D: findings | 6 | `🕹️interaction/🗂️catalogue`, `windows/📈️results`, `📊️results/📑️report` |

Interfaces to agree first: B gives A `view::plan_pose(model) -> EnergyModelCameraPose` and `view::next_hidden(current, verb, selected_zones, all_zones) -> Vec<u32>`; D gives C `catalogue::finding_targets(view, entity_text) -> Vec<String>`.

Fixtures: `…/🧪️tests/🧫️fixtures/<emoji-name>/🔣️.json` next to the owning module (input + expected). Each gets a Rust test and a Python check in the ticket folder that reproduces `expected` with a third-party library.

## Row 3: multi-edit (A; header in C)

No new verb or schema.
- New `E/🧮️reduce-and-helpers/🧮️multi-edit/🦀️.rs`: `reduce_selected(command, doc, selection)`. If the command's target id is in `selection`, take every selected id that `catalogue::resolve`s to the same `family.family`, run `reduce` once per id with the id replaced, concatenate `artifact_mutations` into one `Emit` (one batch, one undo step). Any failure refuses the whole edit. Otherwise plain `reduce`.
- Covers `set-{surface,fenestration,zone,glazing-material,load,shading,hvac,space,gas-material,material,construction}-property`, `set-entity-field`, `set-thermostat-setpoints`.
- Excluded (primary only): property `name`, vertex edits, `set-surface-property` with a partner surface (`boundary` = interzone).
- Thermostat: the command carries all fields. Diff it against the primary's stored values and apply only the changed ones to the others (never `zone`).
- Call sites: `handle` (`interaction.selection(DOMAIN).ids`) and `energy_model_reduce` (`_interaction.selection.get(DOMAIN)`, as `gesture_step` does). Check the retained work publishes a multi-mutation batch as one edit.
- Inspector (`render_rows`): when more than one same-family id is selected, title the section `"{n} selected · edits apply to all"` / `"{n} ausgewählt · Änderungen gelten für alle"`; mixed families: `"Only {family} items change"` / `"Nur Elemente vom Typ {family} ändern sich"`.
- Keyboard: existing controls (Tab, Enter).
- Fixture `🧺️multi-edit`: three zones, ids `[1,2]` selected, `multiplier=3` → two mutations; one undo restores both; `name` → one mutation. Oracle: `jsonpatch` applied to the before document equals the after document.

## Row 8: plan view (A verb, B pose)

- B: new `🧊️model/🧭️view/🦀️.rs::plan_pose(model)`: bounding box of all surface, window and shading vertices; `r = max(dx, dy)/2`; `h = max(r / tan(22.5°) * 1.1, 5)`; `target = [cx, cy, zmin]`; `position = [cx, cy - h*0.001, zmax + h]` (the small south offset keeps north up, because `up` is world Z); `zoom = 1`. Empty model: centre 0, `h = 10`.
- A: verb `view-plan`, no args, `ActionKind::View`, lane `WindowConfig`, label `View plan` / `Draufsicht`, description `Looks straight down on the model, north up.` / `Blickt senkrecht von oben auf das Modell, Norden oben.`. Emit `SetCamera` to the addressed model window; if the addressed window is not a model window, to every `energy.model.3d` instance.
- Keyboard `shift+p`; also in the command palette.
- Fixture `🧭️plan-pose`: vertices → pose. Oracle: `numpy` bbox and pose; projecting with a `numpy` look-at matrix puts +y up on screen.

## Row 14: hide and isolate zones (B state, A verbs)

- B `🧊️model/🎚️config`: record gets `hiddenZones: Vec<u32>` (cap 512) and `camera` becomes **optional**; otherwise the first hide would pin the default pose `[4,-4,3]` over the fitted camera. Drop `Copy`, raise `MAXIMUM_PUBLICATION_BYTES` to 8192. New leaf `🧬️mutations/👁️set-hidden-zones` (copy the layout of `🎥️set-camera`: Rust, `🔣️.json`, `🧬️schema`, law test). Update the schema set (`🔣️.json`, graphql, proto, ts, rs), diff, `exchange`/`admissible`, text and binary io, `🔮️oracles`, `address`ing as for the camera.
- B render: a wrapper `Visible<'a, M>` implementing `EnergySceneModel` (engine `🎬️scene/👁️read`; no engine change) that drops hidden zones' surfaces and their windows. Use it for both the scene and `Building::of`, so hidden geometry cannot be picked. Caption line `"{n} zones hidden"` / `"{n} Zonen ausgeblendet"`.
- A verbs (lane `WindowConfig`, `ActionKind::View`); selected surfaces and windows count as their zone:

| Verb | Key | EN / DE | Result |
| --- | --- | --- | --- |
| `hide-zones` | `h` | Hide selected zones / Ausgewählte Zonen ausblenden | hidden ∪ selected |
| `isolate-zones` | `i` | Isolate selected zones / Ausgewählte Zonen isolieren | all − selected |
| `show-all-zones` | `shift+h` | Show all zones / Alle Zonen einblenden | empty |

  Refusal without a selection: `Select a zone first.` / `Zuerst eine Zone auswählen.` These need the selection, so route them like gestures (`handle` + `gesture_step` path), and check the single keys against framework chords.
- Known limit: zones added after an isolate are visible.
- Fixture `👁️zone-visibility`: `{all, selected, hidden, verb}` → `hidden`. Oracle: Python `set` operations plus `jsonschema` on the config record.

## Row 10: schedule profile (C)

- New `📌️panels/🔍️inspection/📈️schedule/🦀️.rs`: `profile(schedules, target) -> Vec<(label, Vec<f64>)>` and `chart(..) -> ChartView` with `chart_surface` (`semio_plugin_window_kits::chart_kit`, as the results window does). Cargo: add window-kits and `semio-s-plugin-energy-engine-schedule`.
- Constant: 24 equal values. Daily: 24 hourly values, clamped like `ScheduleSet::daily_value`. Weekly: 168 values Sunday first. Annual: default day plus distinct rule days, holiday day, at most 8 series. Time series: first 168 samples.
- `render_rows`: for `family.id_space == "schedule"` return `column([chart, tree])`. Set `decimal_comma` for German; `revision` changes with the values.
- Strings: `Daily profile` / `Tagesprofil`, `Weekly profile` / `Wochenprofil`, `Hour` / `Stunde`, `Value` / `Wert`, `Default day` / `Standardtag`, `Holiday` / `Feiertag`. The chart description lists min and max (screen readers).
- Keyboard: read-only; values stay editable in the fields below.
- Fixture `📈️schedule-profile`: schedule set → series. Oracle: `pandas` hourly series from the same values and limits.

## Row 16: empty-model guidance (B status, C section)

- B `🧵️gestures/🖱️session::status`: no zones and select tool → `No zones yet. Press Z to draw one, or load an example.` / `Noch keine Zonen. Z drücken, um eine zu zeichnen, oder ein Beispiel laden.`
- C `summary()`: when `model.zones.len() == 0`, first section `Start here` / `Erste Schritte` with three `verb_row`s:
  - `Draw zone` / `Zone zeichnen`: `setActiveUtility {utilityId: "draw-zone", windowKindId: "energy.model.3d"}` (framework action; confirm a panel row may dispatch it).
  - `Load example` / `Beispiel laden`: `setActiveExample {exampleId: "demo"}`.
  - `Import model` / `Modell importieren`: `import-model`.
- Keyboard: `z`; rows are focusable, Enter activates.
- Fixture `🌱️empty-guidance`: zone count → expected row actions and both status strings. Oracle: `jsonschema` check of the fixture and each action's args.

## Row 6: findings with selectable entities (D; inspector list in C)

Source: the run's ledger `figures.approximations` (`code`, `ignored`, `entities`) and `ignored_outputs`. `Results.diagnostics` holds the same `coverage_findings` output (pipeline `admit_ledger` and result assembly), so no engine change. `notes_table` already shows them as text; make them selectable.

- D `catalogue::finding_targets(view, text)`: exact zone name first (names may contain `#`); else every `#<n>` token (`"Office #12"`, `"#3 + #4"`), keeping ids that `resolve`.
- D `windows/📈️results`, section `Notes`: replace the table by a tree, one row per finding and one child row per entity, built like `entities::select_row_of` (`interactionSelect`, `merge: replace`). The finding row selects all its targets. Window the rows (`window_section`), never truncate. Unresolvable entities stay text. Check whether the results window kind must declare the `energyModel` interaction (`window_kind_interactions`).
- C `entities::findings_section` (before a run): the same rows. `catalogue::coverage_findings` returns a joined string today; D changes it to `Vec<(String, Vec<String>)>`.
- Strings: `Finding` / `Befund`, `Ignored` / `Ignoriert`, `Approximated` / `Angenähert`, `No findings` / `Keine Befunde`.
- Keyboard: arrows and Enter on tree rows.
- Fixture `🚨️finding-targets`: zones and entity strings → target ids. Oracle: Python `re`.

## Layer reorder rows (C)

`set-construction-property` already has `moveLayerUp` / `moveLayerDown` (`value` = index).
- `📌️panels/🔍️inspection/🦀️.rs`: add `LayerRow::MoveUp { index }` for `index > 0` in `layer_rows`, rendered with `layer_button(.., "moveLayerUp", index)`. One button is enough (moving down = moving the next layer up) and costs one argument map per layer, within the arena budget noted there.
- Label `Move layer {n} up` / `Schicht {n} nach oben`; section title gains `(outside first)` / `(außen zuerst)` after confirming the engine's layer order.
- Keyboard: focus the row, Enter.
- Fixture `🥞️layer-order`: layers, index → new order; test drives the row's action through the bridge. Oracle: `jsonpatch` `move`.

## Site in the panels (C, smallest)

The inspector summary already has all five site fields (`site_rows`), and the artifact tree's Site row opens it. Missing only visibility: move the `Standort` section directly after `Document`, before `Problems`. `mod+shift+g` dispatches `set-site` with no values and does nothing; A removes that keybinding (the chord law needs at least three: `h`, `i`, `shift+p` cover it). Test: assert section order and the five controls in the inspector unit tests; fixture `📍️site-fields` lists the field names, checked against the `set-site` args with `jsonschema`.

## Open checks for the implementers

- A tree body wrapped in `column` (row 10) may break inspector tests that expect a tree root.
- Single-letter chords `h`, `i`: verify no framework binding; `every_bound_chord_reaches_a_command_of_the_artifact` covers only reachability.
- Surface azimuth and tilt stay read-only and overhang stays inspector-only (not in wave A).
