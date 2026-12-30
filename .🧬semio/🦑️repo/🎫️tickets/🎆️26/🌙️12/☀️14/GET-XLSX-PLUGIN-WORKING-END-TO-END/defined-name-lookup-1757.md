# Incremental workbook defined-name lookup

The workbook-selection crate now exposes a one-unit cursor for one exact authored name in an explicit workbook or worksheet scope, shared by both SpreadsheetML dialects. It validates the workbook root and entry namespace, ignores foreign-namespace entries, refuses duplicate groups and duplicate scoped names, and never collects unrelated names or the formula text. The result is a borrowed original XML node exposed only after the scan reaches its terminal frontier.

The cursor is a low-level selector. Its address and selector checks presume the caller holds immutable original data. It grants no Store authority and is not connected to the navigation UI. A retained caller still needs the original workbook owner, target-sheet, visible selection and live-publication checks described in [the Go To integration trace](defined-name-goto-integration-1704.md).

The independent lxml and jsonschema oracle passed all 15 neutral cases in run 20261229T175324891Z-71133-agey71. The fixture-backed Rust law is declared in the production crate. The source-exact isolated Rust check was cancelled when the existing repo wrapper required a second large memory admission. A Rust typecheck and mounted execution have not yet been established.

- 📦️packages/🦀️rust/🦀️.rs 61247bcbede6e32e5bbcb4a96aa1e4a58074d51346f79f9bae1a3b0eab7c2e8a
- defined-name-lookup.rs 57583083be5384639ef91dd4915f73a26cecc2e187dfc5a9d7d9b5855a66ef8a
- 🧪️tests/defined-name-lookup.rs 3e96d0bfdc488b3c8909b678818c5ad82c91452f0415fbafa7849ad4c4078098
- 🧪️tests/defined-name-lookup.json 411aa478156eb21110b994f5ff8b13ba5f59f6bd662b5715d275392568d03e12
- 🧪️tests/defined-name-lookup.schema.json 06bba30aa524ca5d0de9f71649e31f321597ec250378952da63f0f8a4f186319

Rust AST parsing of the exact source, fixture-driven Rust test and crate root passed in run 20261229T175920414Z-4968-fuwefy. This is syntax verification only.

## Case-insensitive lookup for ASCII queries

Worksheet scope takes precedence over workbook scope for unqualified names. Excel name uniqueness ignores letter case within a scope. Microsoft's published rules do not specify an exact Unicode collation. The existing XLSX catalog and calculation paths use Unicode lowercase, so the new opt-in mode compares the same lowercase stream for bounded ASCII requested identifiers. Authored Unicode remains in the XML. For example, an authored Kelvin sign lowers to ASCII k and can therefore match or conflict with an ASCII name. Non-ASCII requested identifiers still use the separate exact authored-name capability. [Microsoft's Excel name and scope rules](https://support.microsoft.com/en-us/excel/names-in-formulas)

The option verifies the ASCII query incrementally, preserves the existing exact default and scans one authored Unicode scalar per comparison unit. It retains duplicate and explicit-scope checks and grants no live Store publication authority. The new runtime mode and fixture compiled only as a syntax and source-extracted comparator check, not as the mounted workbook-selection crate. The independent lxml/jsonschema corpus passed 22 cases in 20261229T183348861Z-38179-8gxf09. The isolated exact Rust comparator passed nine witnesses in 20261229T183521864Z-65927-ymluln, and the three edited Rust files passed AST parsing in 20261229T183454912Z-60213-jm2uk4.
