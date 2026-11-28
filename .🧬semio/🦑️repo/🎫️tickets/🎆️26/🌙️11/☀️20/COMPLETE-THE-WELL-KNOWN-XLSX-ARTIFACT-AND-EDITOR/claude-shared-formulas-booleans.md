# Shared formulas and case-insensitive booleans (BASE xlsx)

Status: code complete; model and mutations crates compile; shared-formula translation tests pass; editor-level tests BLOCKED by other workers' non-compiling tests (see Verification).

## Changes (all under `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/`)
- `🧬️schema/🧮️calculation/📋️shared-formula/🦀️.rs` (new): `expand_shared_formula` and `translate_formula`, relative A1 refs and column ranges shift, `$` parts stay, off-grid becomes `#REF!`, string literals, quoted sheet names, function names untouched. Mounted in `🧬️schema/📦️packages/🦀️rust/🦀️.rs` as `schema::shared_formula`.
- `🧬️schema/💡️inferences/📘️workbook/🦀️.rs`: `extract_cell_value` takes the group masters and the cell position; a dependent `<f t="shared" si/>` reads as the master's translated formula. New `worksheet_cell_refs`, `shared_formula_index`, `shared_formula_masters`. Array formulas keep their text (`t="array"` has text).
- `🧬️schema/🧬️mutations/🧭️canonical-edit/🦀️.rs`: design = materialize. When a shared master stops being the group formula, every dependent becomes an explicit formula (t/si/ref dropped) in the same diff; editing a dependent drops only its own t/si; a cache-only recalculation keeps the shared attributes. The inverse restores each dependent verbatim.
- `✏️editor/🦀️.rs`: `parse_xlsx_boolean`, TRUE/FALSE any case in every locale, plus WAHR/FALSCH in German; `xlsx_canonical_cell_text` canonicalizes to `TRUE`/`FALSE`.
- Fixtures: `✏️editor/🧪️tests/🧫️fixtures/🌐️canonical-cell-text` and `🌐️cell-text-display` extended; new `🧪️tests/🧫️fixtures/📋️shared-formulas/{🔣️.json,📊️workbook.xlsx}`.
- Tests: `📋️shared-formula/🧪️tests/🔬️unit/🦀️.rs`, `🧬️mutations/🧪️tests/🔬️unit/🦀️.rs` (fixture test through every edit and undo, plus the recalculation test), `✏️editor/🧪️tests/🔬️unit/🦀️.rs` (boolean test). `🧬️mutations/📦️packages/🦀️rust/Cargo.toml` gained dev-dependency `serde_json`.
- Oracle script: `shared_formulas_oracle.py` (openpyxl Translator + `formulas`), run with `uv run --no-project --with openpyxl --with formulas python -I shared_formulas_oracle.py <outdir>`.
- Helper: `claude-sf-cargo.sh` (private target dir, `PKG=model|mutations|base|xlsx`).

## Verification (all via claude-resource-guard.sh + claude-sf-cargo.sh, logs in 🗑️generated/)
- `PKG=model cargo test --lib shared_formula`: exit 0, 3 passed (translation fixture vs openpyxl Translator, off-grid `#REF!`, names/strings/sheet qualifiers).
- `PKG=mutations cargo test --lib --features testkit`: exit 0, compiles.
- `PKG=xlsx cargo test --test mutation_laws`: exit 101, compile errors inside the pre-existing mutation unit file (types like `XlsxWorkbook`/`ColdMutation`/`opc_layer` not in scope for an integration target); not caused by this work. My two fixture tests were therefore moved into the base editor unit tests, which the base lib compiles.
- `PKG=base cargo test --lib`: exit 101. My code compiles (the `decode_xlsx` path is fixed); the remaining 5 errors are in other workers' tests in `✏️editor/🧪️tests/🔬️unit/🦀️.rs`: line ~726 `apply_xlsx_mutation` not imported, ~833 `opc_layer::with_demo_entries`, ~863/864 `xlsx_rename_sheet_mutations`/`xlsx_remove_sheet_mutations` not imported, ~895 `recalculation::rewrite_sheet_references` unresolved.
- NOT YET RUN (blocked by the above): `shared_formula_fixture_matches_openpyxl_and_formulas_through_every_edit_and_undo`, `a_cache_only_recalculation_keeps_the_shared_group_intact`, `boolean_drafts_are_case_insensitive_and_german_accepts_wahr_falsch`, the extended `canonical_cell_text_fixture...` and `literal_text_display_fixture...`.
