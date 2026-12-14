# Grouped Creation Preference

Creation selection retains the existing owner-before-host tier. Where that tier contains a checked group with an authored creation target for the exact artifact kind and schema, it selects only the unique editor matching the authored app; an absent or duplicate match is refused. Otherwise the existing most-general-dialect rule remains. Matching the group requires the same checked owner and member binding already used by the retained descriptor lookup. No PDF or specific standard is hardcoded.

The ordinary document-open resolver and explicitly requested surfaces remain unchanged: PDF 1.4 and 1.7 schemas are distinct and the existing resolver already filters kind, schema and pack schema hash before dialect selection.

The language-neutral six-case fixture passed its independent AJV/SQLite oracle in 20261212T114756989Z-79537-hw9cyj. A small isolated rustc harness executed the actual Rust matching and uniqueness helper against all six fixture cases, run 20261212T114836201Z-80136-zfdq21; its binary was removed. Full catalog compilation and mixed-runtime integration were not run.

Changed: 🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/📚️verified-catalog/🦀️.rs and child 🎯️creation-preference/{🦀️.rs,🧪️tests/🔣️.json,🧪️tests/🟦️.test.ts,🧪️tests/🦀️.rs}.
