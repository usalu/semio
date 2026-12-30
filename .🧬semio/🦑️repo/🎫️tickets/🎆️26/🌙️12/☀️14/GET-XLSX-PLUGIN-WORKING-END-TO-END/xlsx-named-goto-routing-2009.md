# Named-cell Go To and release verification

Go To now has a route for one defined cell on the originating worksheet. The parser recognizes bounded A1 before considering workbook names. The new route holds the same original worksheet read as Find, resolves local names before workbook names using case-insensitive lookup, and sends a valid target through the established merge and visibility checks. Missing names and names for ranges or other worksheets issue localized notices. Go To completes merge lookup before requesting visibility work, so it avoids reopening the completed lookup while the visibility cursor advances.

The name-aware entry remains gated by exact host-window publication. The registered command still accepts A1 addresses. The workbook fixture checks English and German notices, mixed-case lookup, local scope shadowing, and selection preservation for missing names, ranges and other worksheets.

- Shared syntax fixture. The pinned Rust compiler executed the production Go To parser and the imported production A1 source in `20261229T200437472Z-95639-wwn9vk`. All 22 shared cases passed. The selector and assertions also typechecked against the real model metadata in `20261229T200456625Z-97242-6160s3`.
- Independent syntax check. Python jsonschema and openpyxl checked the same 22 cases in `20261229T195353680Z-71353-nnvbws`.
- Browser fixture. openpyxl read the exact generated workbook in `20261229T200514686Z-99382-snf0en` and confirmed global, worksheet-local, foreign, range and missing-name fixtures. The browser test lists its ten steps without opening a release. Actual receipt-bound browser execution is pending.
- Command wire. The Go To command carries the sheet display name and its relationship ID plus the defined name in tag 13. The native round-trip test is authored and awaits the exact native build.
- The previous native receipt `0f9d4bfed3b1c20d14c238f0337325d6ec673cf6de51c84c9cd4c75428f29e6e` stopped at a transitive missing module. The frozen renderer parent referred to `📌️scoped/🦀️.rs` while the child was absent. The local checkout now holds both files. The readback scripts check this pair as well as the new Go To inputs. See blocker `g1-m11-1049` and exact evidence `20261229T200739097Z-25757-44zy48`. Replacement native run `20261229T200846749Z-34729-fpop2y` is active.

The bounded grammar follows the relevant spreadsheet naming rules for the ASCII names used by this workflow. [Microsoft Excel names in formulas](https://support.microsoft.com/en-us/excel/names-in-formulas)

## Additional verification

- The independent protobufjs reader and writer reproduced the exact tag-13 bytes in `20261229T200951255Z-39454-a8lw39`. The Rust wire law also checks that every shorter prefix and an extra trailing byte are refused.
- The production defined-cell cursor passed 14 cases with pinned Rust in `20261229T201108534Z-46330-4f0oxd`. The source and owner API audit is in [the named Go To type audit](./xlsx-named-goto-type-audit.md).
- Moved two preexisting tests out of the split Find package because they referenced parent editor and sibling profile modules. The clipboard and selection-mode law is in the Base editor's integration target. The all-profile shortcut law is in the XLSX package's window-model scope target. The isolated Find package uses the actual worksheet-pin owner and has a fixture-based typed route law. Fixture resolution and test placement were checked in `20261229T201347226Z-64678-3m2mwn`.
- Native source `74b1b3226975c5ea12ea463fb7e0781e4aef90198319aac57ea929b6f0fe597d` had 110 inputs match, then an SQLite lock stopped test planning. The reattempt resumed substantive test preparation on `914173b02c3c9cfb9af47bdfd42c3f3fba05ed3837399cb96cc232fa66c5e944`, again with 110 checked inputs before the later test relocation. Both native sources contain the repaired renderer pair.
