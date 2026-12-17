# Reference Work Source Split

The proposed acyclic split moves the complete workbook formula and array-group inventory layer into a sibling `🧮️workbook-formulas` crate. It depends only on the existing framework, model, mutations and workbook-source owners; reference-work explicitly re-exports its paid modules.

The canonical `measureRustCrate` source-closure scanner, run with the actual wasm cfg and an in-memory overlay, measured reference-work at 12 files, 170,032 bytes and 1,776 active lines, and workbook-formulas at 11 files, 130,353 bytes and 703 active lines. The limits are 32 files, 262,144 bytes and 4,000 active lines. The longest proposed absolute path is its Cargo manifest at 166 Unicode scalars and 229 UTF-8 bytes, below 256 on both measures. `measure-formula-split.ts` reproduces the overlay without modifying source files.

The move and path-only workspace and lockfile updates were applied after the concurrent focused test had built. The canonical wasm scanner was rerun on actual source (`measure-formula-actual.ts`): reference-work has 12 files, 170,012 bytes and 1,756 active lines; workbook-formulas has 11 files, 130,353 bytes and 703 active lines. All declared dependency and library paths exist. Native compilation remains queued.
