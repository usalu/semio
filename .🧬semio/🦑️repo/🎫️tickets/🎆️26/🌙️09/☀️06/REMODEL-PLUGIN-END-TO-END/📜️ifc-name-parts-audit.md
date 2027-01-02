# IFC name parts recovery

The parent restored authored `name-parts.rs` from matching peer copies; the local file is 11766 bytes with SHA-256 `3f23c59841100fd96baa96384698e3933a7acf63e02bf0321a24d48cc1738178`. Its join signature matches the existing `NameWork::join_parts` caller. It checks cancellation, validates staged UTF-8 parts using the canonical `StagedTextParts`, bounds the name to 255 characters and 1020 bytes, and uses quoted, settled original construction; the caller checks original source identity and retires the construction and output. Existing tests cover denial, cancellation, source rebinding, reassembly and retirement.

The recovered module references `name-parts-cases.json` twice under `cfg(test)`, but that authored fixture is absent locally; IFC test compilation remains blocked until it is recovered. Runtime compilation and tests were not run here.

## Fixture recovery

`✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/✏️editor/name-parts-cases.json` was absent and restored exclusively from sanctioned peer reads. g1-m14 and g1-server returned identical 904-byte contents, SHA-256 `ac48560fe702a996f82fa799a02f53f1e9ccd793090fa42859e211b2b4470868`; local readback matches and the document parses as JSON. No build was run.
