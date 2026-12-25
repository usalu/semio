# XLSX out of the energy component (edit list, not applied)

## Route: remove energy's xlsx export and make xlsx optional in the table exchange

No existing crate writes xlsx without the three over-limit crates:

- `xlsx-base-model` (the workbook types) depends on `xlsx-base-vocabulary`.
- `xlsx-base-io` (the encoder) depends on `xlsx-base-mutations`, which depends on `xlsx-base-calculation`.

Removing the xlsx export alone is not enough. CSV goes through `semio-s-artifact-stdio-exchange-table`, which depends on `xlsx-base-model` and `xlsx-base-io` unconditionally. So part B is required.

Checked on `🌎️hub/Cargo.lock` (not by cargo): with A, B and C applied, `semio-hub-energy-component` reaches no crate with `xlsx` in its name. Assumption: the limit gate admits only crates cargo really builds, so a disabled optional dependency is not measured.

Paths: `T` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🔁️exchange/📊️table`, `A` = `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model`, `E` = `A/🏅️standards/🔖️1/🪆️subsets/✳️any`.

## A. Composition

`🌎️hub/🧩️compositions/🔋️energy/📦️packages/🦀️rust/Cargo.toml`: delete (no `.rs` file of the composition uses it)

```toml
semio-s-artifact-stdio-xlsx = { workspace = true }
```

## B. Table exchange

`T/📦️packages/🦀️rust/Cargo.toml`: replace the three xlsx lines and add the features table.

```toml
semio-s-artifact-stdio-xlsx-base-model = { workspace = true, optional = true }
semio-s-artifact-stdio-xlsx-base-io = { workspace = true, optional = true }
semio-s-artifact-stdio-xlsx-base-number-format = { workspace = true, optional = true }

[features]
default = ["xlsx"]
xlsx = ["dep:semio-s-artifact-stdio-xlsx-base-model", "dep:semio-s-artifact-stdio-xlsx-base-io", "dep:semio-s-artifact-stdio-xlsx-base-number-format"]
```

`T/🦀️.rs`:

- Put `#[cfg(feature = "xlsx")]` above `#[path = "📕️xlsx/🦀️.rs"]` / `pub mod spreadsheet;`.
- In `export_tables`, replace the `TableFormat::Xlsx` arm with:

```rust
        #[cfg(feature = "xlsx")]
        TableFormat::Xlsx => spreadsheet::write(&aligned, &mut losses)?,
        #[cfg(not(feature = "xlsx"))]
        TableFormat::Xlsx => return Err(ExchangeError::new("this build has no XLSX codec")),
```

- In `import_tables`, the same with `TableFormat::Xlsx => spreadsheet::read(bytes, &mut losses)?,`.

The other workspaces keep the default feature, so their behaviour does not change.

`A/Cargo.toml`, under `[workspace.dependencies.semio-s-artifact-stdio-exchange-table]`, add:

```toml
default-features = false
```

## C. Energy

1. `E/🚪️io/📤️export/🦀️.rs`: delete
   ```rust
   #[path = "🧵️serializers/🗿️artifacts/📕️xlsx/🔖️ecma-376/✳️any/🦀️.rs"]
   pub mod xlsx_results;
   ```
2. Delete the folder `E/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📕️xlsx` (`🦀️.rs`, `🟦️.ts` = `export {};`, `🧪️tests/🔬️unit/🦀️.rs`).
3. `E/🚪️io/📤️export/📦️packages/🦀️rust/Cargo.toml`: delete `calamine = "0.36"`; in `description` replace `csv and xlsx results` with `csv results`.
4. `E/🚪️io/📤️export/📋️results-tables/🦀️.rs` line 1: `the shared input of the csv and xlsx serializer leaves.` → `the input of the csv serializer leaf.`
5. `E/✏️editor/🎮️commands/🦀️.rs`:
   - `RESULT_EXPORT_FORMATS` → `&[("csv", "stdio.csv", "CSV")]`
   - `Command::ExportSurfaceResults { format: text_or("format", "xlsx") }` → `text_or("format", "csv")`
   - `as a CSV or XLSX file` → `as a CSV file`
   - `als CSV- oder XLSX-Datei herunter` → `als CSV-Datei herunter`
6. `E/✏️editor/🔀️file-transfer/🦀️.rs`: delete the `"xlsx" => binary_download(...)` arm; in the module docstring replace `as CSV\n//! or XLSX.` with `as CSV.`
7. `E/🧬️schema/📸️snapshot/🦀️.rs`: remove `"stdio.xlsx", ` from `ENERGY_MODEL_EXPORT_STDIO_KINDS`.

The existing test `every_offered_format_is_a_declared_export_kind_and_every_declared_kind_is_offered` covers 5 and 7.

## Reason to record

Energy offers surface results as CSV only: every XLSX writer in the repository goes through `xlsx-base-calculation`, `-mutations` and `-vocabulary`, which exceed the crate source limits and refuse the component build. XLSX can return once stdio splits those three.
