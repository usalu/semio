# Process3d panel labels (2026-12-15)

## Verdict: accidental

- The 15:50 rewrite of catalogue, inspection and workshop was based on `HEAD`, not on the Dec 13 sources. `HEAD` never had the checklist/preview rendering (grep of `HEAD` finds the symbols only in `preview`).
- Newest `.cache/f/lost/*` copies (one each, mtime Dec 13 23:07) already use `CatalogText.resolve(labels.locale())`, `MeasureRecipe`, `Stock.material`, `crate::preview::{assess, checklist, description_text, fit, reason}`; the Dec 14 unit tests are byte-identical to the lost test copies.
- `Process3dLabels` (terminology) was also reset to `HEAD` plus 22 lines with guessed values (`rule_status_error` "Violated", `unit_count` "pcs", `step_size_field` "step", ...) that contradict the tests ("Error"/"Fehler", "Schrittweite", "Step size").
- No newer schema or locale file removes the labels: `rules_field`, `tool_field`, `duration_field`, `range_field` all exist in the lost terminology. Deliberate removal: not supported by any evidence.

## Restored (from lost, no test or generator edits)

- `🗣️terminology/🦀️.rs`: lost copy verbatim (all 46 `ProcessMeasure` variants covered, so the `_ =>` arms are gone). Superset of the previous labels by name.
- `📌️panels/🛍️catalogue`, `🔍️inspection`, `🛠️workshop`: lost copies. They provide the `✕`/`⚠` prefixes, `Tool:`, `Duration`, `Rules:`, `Kerf (mm)`, `Range ... (Step size ...)`, plus the rule checklist rows and machine/capability descriptions.
- Catalog migration kept: the lost code is already `CatalogText`-based, `snapshot.stock_payload.material`/`stock_pose` exist, `installed_catalogs` returns `Arc<Vec<MachineCatalogs>>` (coerces to the slice the lost code takes), Frustum arm already present, machine label commit `label` is accepted by the inspector command (sets `en`; `label.<locale>` also handled).
- Dropped from the migration edits: the split `label-en`/`label-de` machine fields (the Dec 14 test commits `machine.label.input` with field `label`) and the `workpiece_target(slice)` call (the lost inspection routes through `piece_actions`).
- Backups of the 15:50 versions: scratchpad `bak/`.

## Static verification (no cargo)

- Every `labels.X` used by preview, catalogue, inspection, workshop exists in terminology (script, no missing).
- Every `MeasureRecipe::X` and `ProcessMeasure::X` used exists in the model enums.
- Expected strings traced: `✕ Error:`/`✕ Fehler:`/`⚠ Warning:`/`⚠ Warnung:` (preview `line_of`: symbol + `rule_status_error`/`validation_warning`), `Tool: `/`Duration ≈ 30 s` (`description_text`), `Kerf (mm)` (inspection label + `unit_suffix`), `Bereich: 1mm … 100mm (Schrittweite 1mm)` (`range_field` + `range_text` + `step_size_field`), `… Checked at placement:` (`rule_status_pending`), `Rules: OK` (`rules_field`), `range-diagnostic.json` texts vs `parameter_range_outcomes` messages. Scenario generators (`gen-actions-de.py` Rules/Tool/Duration to Regeln/Werkzeug/Dauer) agree with the DE label values.

## Not done / open

- Nothing compiled or run (cargo refused). Compile risk: the lost panels call kit/inferences APIs (`piece_actions::is_piece`, `target_object`, `step_of_target`, `profile_stock_supported`, `StockMaterial::is_concrete`) that exist by grep but were not type-checked.
- Catalogue stock quick-swap sends `setStock` with `material`; confirm the command accepts it.
- `🗿️artifact` panel is still the 119-line `HEAD` version (lost copy is the 467-line piece-tree panel; its Dec 15 test differs from the lost one). Out of scope, needs a separate decision.
- The `.🧬semio` e2e scenarios (`gen-actions-machines.py` Dec 6 base) unchanged; not regenerated.
