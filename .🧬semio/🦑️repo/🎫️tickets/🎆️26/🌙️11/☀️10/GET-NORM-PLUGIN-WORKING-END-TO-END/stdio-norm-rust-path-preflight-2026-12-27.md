# Stdio and Norm Rust source path preflight

A 256 MB admitted, bounded live-tree scan inspected literal Rust `.rs` path attributes in 6,984 non-test-path stdio artifact files and 11,410 non-test-path Norm files. Four directly resolved production XLSX paths were absent on recheck:

- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🎭️modes/👁️view/🪟️windows/🪟️main/pie-geometry.rs` and sibling `cartesian-geometry.rs`: both are unconditionally declared by `chart-cache.rs` and called by chart rendering. The former caused the sealed-cut failure.
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/🔢️number-format/🎨️inherited-style/🦀️.rs`: unconditionally declared and used for columns and cell format lookup in its parent `🦀️.rs`.
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🪡️worksheet-cells/pane.rs`: unconditionally declared and reexported by its parent `🦀️.rs`.

These are live source-path absences, not proof all are reached by the selected release graph. Remaining scan candidates included `#[cfg(test)]` modules, escaped Unicode literal paths and inline modules with `#[path = ".."]` or another directory; resolving attributes relative only to the containing file produces false positives for these. Directory `#[path = "."]` attributes were excluded. The scan does not evaluate arbitrary cfgs, nested Rust module base directories, generated files, implicit modules or type errors, and is not a complete compiler closure proof. No source was changed and no Cargo command was run.


## Inherited-style owner repair

The complete existing implementation in viewer `🪟️main/inherited-style.rs` had the exact missing `columns` and `cell` interface, with cell, custom row, column, then default precedence. It was moved unchanged to `🔢️number-format/🎨️inherited-style/🦀️.rs`, and viewer `🧬️projection/🦀️.rs` now reexports it from the already-declared `semio-s-artifact-stdio-xlsx-base-number-format` dependency. The missing target was exclusively created after rechecking; original and projection were rechecked before switching. No algorithm or Cargo dependency changed. Existing viewer `viewer_style_lookup_matches_openpyxl_and_revision_lookup` provides a neutral openpyxl fixture and independent revision lookup oracle. The Rust test was not run: the release compilation is active and its viewer dependency graph also contains the independently owned missing chart files. No Cargo operation was started.
