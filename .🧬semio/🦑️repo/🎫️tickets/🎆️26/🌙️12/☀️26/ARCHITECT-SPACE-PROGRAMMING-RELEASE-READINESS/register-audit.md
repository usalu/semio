# Register editor audit

- Selecting an unknown register could persist a misleading empty view. The window selection boundary now rejects unknown identifiers.
- The empty register message now resolves in English and German.
- Register patches replaced nested objects, so changing an area target could discard its unit and minimum. Object fields now merge recursively; arrays and scalar values remain replacements.
- Non-space register cards and rows now target the program interaction domain. The space register uses a windowed table with revision-pinned target area and occupancy inputs, and preserves names, codes and quantity units. `setSpaceQuantity` accepts blank or finite nonnegative numbers, including a decimal comma, and preserves other fields. The inspection panel receives no selection and the space table does not yet project row picks or selection highlighting.
- Space names and codes also use revision-pinned editable cells. `setSpaceText` emits a typed register-row replacement and preserves the exact text, including empty strings, as permitted by the snapshot schema. It rejects unknown fields and missing rows. Both text and quantity commands avoid invented field length limits. The stable element-based row key and existing quantity action preserve the quantity cells' retained draft identities.
- The language-neutral `space-text.json` vectors cover quotes, Unicode and empty values. The independent fast-json-patch and Ajv test uses the actual name/code property schemas and passed one test with ten assertions. Nightly rustfmt parsed the four touched Rust files successfully; `git diff --check` passed. The new Rust behavior and render tests await the queued native build.
- Regression coverage was added to the window ownership and editor unit suites, with a JSON space patch vector. Both `repo test-file` calls timed out after 300 seconds without progress.

## Non-space register window

BlockList windows block payloads but requires every step header, so the former one-step-per-entity projection serialized and built the complete register. The register now uses the shared pick-aware indexed table, with a single localized Name column and the existing `program`/`entity` interaction. Its window reports the complete row count and requests only visible rows; the shared overlay owns selection state. Row keys and cell targets derive from the stable entity ID. Long names use the existing paged read-only text surface. The UI table's existing bounded identity format still applies to unusually long entity IDs.

`editor/🗂️catalog/🦀️.rs` now exposes `register_row_at`, borrowing only the indexed ID and label, and shares one register-to-field mapping with the existing full catalog projection. The register window uses that accessor without constructing complete entity values. The neutral `register-window.json` is checked by a Lodash slice oracle (1 pass, 2 assertions). Rust viewport and catalog-parity tests were added in the register window; they remain unrun pending native capacity. Rustfmt parsed the edited Rust files and a scoped diff check passed.

## Non-space register accessible labels

Each visible editable non-space register name previously used the same accessible name, `Name`, for every row. It now includes the localized entry ordinal and current name, such as `Name · Entry 1 · Client` / `Name · Eintrag 2 · Kunde`, clipped at the existing UI text capacity. The actual draft value, stable entity pick, publication revision and rename action are unchanged. Long read-only draft labels use the same context; ordinary non-input table cells are unchanged.

The neutral `🔣️accessible-entry.json` fixture and schema cover English, German and an empty name. Independent Ajv and SQLite validation passed 4 assertions (`20261227T073947278Z-70158-c8dg77`); rustfmt parsed the actual register source (`20261227T073959397Z-72233-5a69xj`). A native projection regression checks that a stakeholder row exposes its contextual label and still binds `renameRegisterItem`; it remains unrun while native admission is occupied. No integrated browser or screen-reader result is claimed.
