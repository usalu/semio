# 🔋️ Plugin errors, agent B: energy (scope reduced by the coordinator)

Nothing was compiled. Changed Rust files only passed `rustc -Zparse-crate-root-only` and were read by signature. remodel, raster, lowpoly, vcs, architect: no file changed (only their error logs were read).

Causes: **a** = others published only part of a change, the rest was taken from them; **c** = broken everywhere, corrected here.
"g1-m15" = read from that machine with `peer-read.py`; those files were never published.
`A` = `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any`.

| File | Cause | Where the missing half came from | Change |
|---|---|---|---|
| `…/⚙️engine/🧪️sim/🔚️close/🦀️.rs` | a: merge lost one `if` line (stray `}`) | live tree | line 259 restored; file now equals live |
| `A/🧵️simulation-session/💡️inference/🦀️.rs` | c: `EnergyJob::live_meters` went away when the ledger replaced the meter table | none (live, view, src are all old) | `totals()` reads `LedgerFigures` |
| `A/🚪️io/🦀️.rs` | a: `derived_analysis` (`EnergyModelAnalyzer`) lost; composers expected the old import/export return types | live tree | whole live file |
| `A/🧬️schema/🧬️mutations/🥂️window-layer/{🧊️create-glazing,🫗️delete-glazing,🫧️create-gas,💨️delete-gas}/{🔣️.json,🧬️schema/🔣️.json}` | a: JSON never published ("No such file") | g1-m15 | 8 files added |
| `A/✏️editor/…/📈️results/🎚️config/🧬️schema/🧬️mutations/🎚️set-view/{🔣️.json,🧬️schema/🔣️.json}` | a: same (not yet reported by the compiler) | g1-m15 | 2 files added |
| `A/🚪️io/📤️export/📦️packages/🦀️rust/Cargo.toml`, energy `Cargo.toml` | a: semio serializers without their dependencies | live tree | entries below |
| `A/🚪️io/📦️packages/🦀️rust/Cargo.toml` | a: same, for the routes | live tree | whole live file |
| `A/🚪️io/📥️import/🦀️.rs`, `🗂️any/🦀️.rs`, `🧩️deserializers/…/📰️xml/🔖️1.0/🌿️gbxml/**` (sources, unit test, 2 fixtures, third-party manifest) | a: editor and io already call `import::any` and `import::gbxml` | g1-m15 | added |
| `A/🚪️io/📇️routes/🦀️.rs`, `📤️export/📣️report/{🦀️.rs,🧪️tests/🔬️unit/🦀️.rs}`, `📤️export/🧵️serializers/🗿️artifacts/🧿️semio/🔖️v1/🦀️.rs`, `✏️editor/📄️natural-file/🦀️.rs` | a: `report::warnings`, `line(_, german)`, `summary(_, german)` and their callers | g1-m15 (semio file equals live) | taken whole |
| `A/🚪️io/📥️import/⚡️idf/🦀️.rs` | c: nobody had moved it to the new report API | none | refusal detail uses `report::object` (kind, name, code; language neutral) |

## Cargo.toml entries (lock files to update)
- energy workspace `Cargo.toml`, `[workspace.dependencies]`: `semio-framework-geometry`, `semio-s-artifact-stdio-semio-{base,brep-snapshot,mesh-snapshot,model-snapshot}`
- `…-model-export`: `semio-framework-geometry`, `semio-s-artifact-stdio-semio-{base,brep-snapshot,mesh-snapshot,model-snapshot,table-model}`
- `…-model-io`: `semio-framework-value`, `semio-s-artifact-stdio-semio-{brep-snapshot,mesh-snapshot,model-snapshot,table-model}`
- `…-model-import`: `semio-s-artifact-stdio-semio-{mesh-snapshot,model-snapshot}`, `semio-s-artifact-stdio-xml`
- `…-model-editor`: `semio-framework-diagnostic`

## Still open
1. **Framework, blocks `…-mut-window-layer`** ("source owner is not an exact registered domain operation"). g1-m15 has the same projection without them. In `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json`, `mutationDomainOwners` → energy mutations root → `🥂️window-layer`, add
   `"🧊️create-glazing": "create-glazing-material", "🫗️delete-glazing": "delete-glazing-material", "🫧️create-gas": "create-gas-material", "💨️delete-gas": "delete-gas-material"`,
   then regenerate `🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🔣️mutation-authority.json` (`repo run @semio-tech/dsl-derive-rs:generate`). Without this the four authority errors and their eight trait-bound errors remain. The derive output behind them has never been type checked here.
2. Not taken (not needed by a known error): the weather split (`mut-model-weather`, live `📥️import` Cargo.toml and EPW file) and the gas split (`mut-window-layer-gas`; live's energy workspace names its member but no sources exist in live or view; do not bring that Cargo.toml line without the crate).
3. The gbXML third-party test is `#[ignore]`d by its author (no licensed fixture); its `🐍️.py` oracle was not found on g1-m15.
4. Crates behind the failed ones (editor, inspector, io, import) were only checked for undeclared crates and missing `#[path]`/`include_str!` files, not for type errors. A further compile round is likely to report more.
5. `totals()` now takes heating and cooling from the ledger load columns (zone multipliers applied, unlike the old meters) and peaks as hourly means. BESTEST 600 has multiplier 1; the inference test should confirm the tolerance.

No hub component was touched.
