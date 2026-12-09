# test-contract g2-ui-B (rows, text-elements, drag-preview)

Status: migrated and registered; NOT yet verified (probe, parity and Rust compile were queued behind machine capacity for 20+ minutes when this was written; logs in `🗑️generated/test-contract/g2-ui-B/`).

| case | oracle (registry id) | adapters | verified |
|---|---|---|---|
| 📜️rows | tui-rows-fast-check (fast-check 3.23.2: filter laws as properties, plain ICU-lowercase token scan answers queries and scan bounds from subject raw bytes; viewport/pointer/list-model are fixture vectors) | 🦀️.rs subject, 🟦️.ts oracle | no |
| 🔬️text-elements | tui-text-elements-d3-hierarchy (d3-hierarchy 3.1.2 stratify for filter ancestors, Intl.Segmenter for caret clusters, string-width for cells/width modes; signal/paint traces are fixture vectors) | 🦀️.rs subject, 🟦️.ts oracle | no |
| 🪟️drag-preview | tui-drag-preview-string-width (string-width 7.2.0 for grip/tab size, structural preview-vs-committed chip comparison; other laws are fixture vectors) | 🦀️.rs subject, 🟦️.ts oracle | no |

Changes: features rewritten (Outline replaced by one scenario iterating the 15 fixture cases); fixtures extended (`🧫️fixtures/📜️rows`, `🪟️drag-preview`, new `🔬️text-elements`); 3 oracles and subjectHostPackages (semio-ui-tui-widgets, -frame, -engine) added via manifest.py; baseline entries via baseline.py (no new packages). Legacy in-crate tests deleted with their `#[path] mod` lines (cell-model rows module, tests companion lib, engine lib).

Known risks to check on first run: Debug-formatted expected strings in fixture `vectors` (held-backspace Alt+Backspace guess `NavigateBack`; tree filter with no match, query `zzz`, assumed visible `[]` and selected null); Intl.Segmenter vs unicode-segmentation on the family/flag/jamo samples; debug-build time budgets; independent Taffy oracle replaced by string-width plus chrome cells (Rust oracle crates are refused).
