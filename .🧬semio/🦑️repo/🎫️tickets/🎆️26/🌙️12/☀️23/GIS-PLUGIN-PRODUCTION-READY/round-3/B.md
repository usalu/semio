# Worker B: attributes and styling in the 2D map editor

E = `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`

## What works and how it is reached
| Feature | Reached by | Behaviour |
| --- | --- | --- |
| Select by Attribute | palette, rail; context menu on empty map (attribute, then value = equals) | equals, not equals, contains, less, greater, exists; numbers by size; replaces the selection, frames the matches, says how many |
| Colour by Attribute | palette, rail (form); context menu submenu (up to 12 attributes) | up to 8 categories (Okabe-Ito) or 2–9 classes, equal interval or quantile; selection, else all; one undo step; at most 5,000 features |
| Reset Style of Selection | palette, rail, context menu | removes colour, width, opacity |
| Inspector | Inspection panel | colour swatch + hex, width 0.1–64, opacity 0–1; "Layer default" when unset; reset row action |
| Table panel | panel tab Table/Tabelle | name, Geometry, 4 attribute columns scrolling inside the panel; filter, sort, pager above 24 rows; click selects; Enter, double click or focus action frames |

- The attribute argument of the form is free text: the command form has no document-fed choices.
- Buffer and Simplify already default to 100 m and 10 m without arguments, so their context rows work (unchanged).
- New window config field `tableView` with mutation `set-table-view`.

## Files
- New: `E/🎮️commands/🎨️attributes/` (with `🧮️classify`, `📊️table`, `🧪️tests`), `E/📌️panels/📊️table/`, `…/🎚️config` mutation `📊️set-table-view` and its fixtures.
- Edited: `E/🦀️.rs`, `🧾️manifest`, `🧭️play-app-editor`, `🕹️commands-and-retained-jobs`, `🗣️terminology`, `📌️panels/🔍️inspection`, crate mirror, `🧪️tests/🔬️unit`, `🎮️commands/🗺️features`, the `🎚️config` record/schema/diff/mutations/tests, the config conformance case, the schema document index, and the renderer `🗣️Interpreter/🧱️node-tree/🟦️.tsx` (`contain: inline-size` on the table).

## Tests run
- d3 oracle `attributes/🧪️tests/🟦️.test.ts`: 6 passed.
- `rustc --test` on classification, and on table and quick-menu logic with stub types: passed.
- Window-config TypeScript law: passed. Oracle digests: 90 files, 0 wrong.

## Not verified
- I ran no cargo (the coordinator builds); no Rust test of the editor, config crate or panels was run by me; `rustfmt` is not installed.
- The panel-width, pager and context-menu fixes are not yet seen in the browser; the renderer change has no test; 44 px touch size not checked.

## Class legend
- Features with their own colour now get a legend under the layer rows (same collapsible panel, scrolls): attribute name, then swatch and values, or "min to max" for number classes; EN/DE, named list.
- Derived from the document on each descriptor build (`classes` in the map descriptor), nothing stored. First attribute, most used first, whose value decides the colour: non-overlapping ranges, else at most 12 listed values; fewer than 2 or more than 12 colours: none. One pass without colours, early stop per attribute. 1.2 ms for 6,000 features (native, optimised). There is no cache per document revision.
- The native wgpu map chrome does not show it; nothing seen in a browser yet.
- Tests run: d3-array oracle 1 passed; renderer `🖊️editing` 23 passed (includes the legend in EN/DE); `rustc --test` with stub types: fixture cases passed. The Rust test in the gis-policy unit suite has not run.
- Files: `G/🗺️tiles/🌍️gis-policy/{🦀️.rs, 🗂️class-legend/🦀️.rs (new), 🧪️tests/🔬️unit/🦀️.rs, 🧪️tests/🗂️class-legend/🟦️.test.ts (new), 🧪️tests/🧫️fixtures/🗂️class-legend/🔣️.json (new)}`; `E/🎮️commands/🎨️attributes/{🦀️.rs, 📊️table/🦀️.rs}`; `E/📌️panels/📊️table/🦀️.rs`; `🧰️framework/…/🧭️TiledMapHost/{📐️map-parsing/🟦️.ts, 🛠️map-editing/🟦️.tsx, 🧪️tests/🖊️editing/🟦️.tsx, 🧪️tests/🧫️fixtures/🗂️class-legend/🔣️.json (new)}`; `🧰️framework/🔨️modules/🖱️ui/🌐️i18n/🗺️map/🟦️.ts`. (G = gismap artifact folder.)
