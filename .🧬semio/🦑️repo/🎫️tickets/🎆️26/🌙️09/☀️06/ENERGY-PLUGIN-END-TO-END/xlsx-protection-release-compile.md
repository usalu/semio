# XLSX worksheet protection release compile

The WASI release log at /Users/ueli/.l/3f08/x/p-16c1dec9/m/components/runs/wwRgwXh/l/cargo-release-00-lean.log:148926 reports E0432: number-format/cell-protection.rs imports worksheet_cells_protected through the XLSX base model vocabulary, but that symbol was absent. The model package directly reexports semio_s_artifact_stdio_xlsx_base_vocabulary as vocabulary. The live vocabulary now defines the missing function at that shared owner, so the existing import resolves at source level. repo claim who reported both the vocabulary and caller paths unheld; the distinct set-worksheet-pane subtree is held by codex-energy-pane.

The routine validates the SpreadsheetML worksheet root, accepts Transitional and Strict namespaces, only considers direct sheetProtection children in the worksheet namespace, refuses duplicates and invalid XML boolean values, and implements the default false and true/1/false/0 forms for the unqualified sheet attribute. It does not interpret passwords or change style resolution.

The language-neutral worksheet-protection.json fixture and worksheet_protection_matches_fixture test cover absent and default values, lexical forms, Strict prefixes, foreign elements, malformed booleans, duplicates, and invalid roots. Focused source checks confirmed exactly one declaration, the model reexport, caller import, ten unique cases and their fixture-test link. The existing repo show projects query could not run because its sealed graph image is missing. No duplicate native or WASI build was launched; the Rust fixture test and release compile remain to be run through repo against the shared build.

The independent `xlsx-protection-oracle.mjs` uses the repository-installed JSDOM 24.1.3 XML parser and independently resolves namespaces, direct children, typed booleans and refusal cases. From the repository root, the following command passed all 10 cases with exit code 0:

```sh
SEMIO_LANGUAGE=en SEMIO_REPO_SEAL=sealed SEMIO_REPO_SELF_REINSTALL=off repo tools exec --light bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/xlsx-protection-oracle.mjs'
```
