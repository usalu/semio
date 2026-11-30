# Details crate split

## Cause
`repo cargo` refused `semio-s-artifact-stdio-contract-editing-details`: 19 of 32 source files and 276999 of 262144 bytes. The hard budget (`CRATE_HARD_BUDGET`: 32 files, 262144 bytes, 4000 lines in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️authoring/📦️crate-tree/🗺️plan/💰️budget/🟦️.ts`, enforced in `⚡️caching/🦀️cargo/📦️units/🧬️definition/🟦️.ts`) counts every source and generated input of the crate's module graph, tests and `include_str!` fixtures included. Ticket `26/11/29/ARTIFACT-PANELS-HOLD-ONLY-THE-ARTIFACT-TREE` added the artifact-tree kit, its specs (43 KB table), two law files and 61 KB of fixtures to this crate.

## New layout
New crate `semio-s-artifact-stdio-contract-editing-artifact-tree-view` at `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/✏️editing/🌲️artifact-tree-view/` (the name `🌳️artifact-tree` was taken by the editing crate's tab module).
- `🦀️.rs` root, `🌳️artifact-tree/🦀️.rs` (kit), `🗂️artifact-tree-specs/🦀️.rs` (specs), moved unchanged except the kit now owns its three private helpers `error`, `text`, `label` (own error text) instead of reaching into the details crate's `pub(super)` labels module.
- `🧪️tests/🔬️unit/🦀️.rs` (arena guard, minimal lazy snapshot, `LazyPixels`, key finders), `🌳️artifact-tree-laws`, `🗂️artifact-tree-specs-laws`.
- `🧪️tests/🧫️fixtures/🌳️artifact-tree`, `🗂️artifact-tree-specs` (with `gen.py`, `hand.json`; `gen.py` reads the specs by the same relative path).
- `📦️packages/🦀️rust/Cargo.toml` and `📋️project.json`.
Direction: the new crate depends on `…-editing` and `…-editing-details` (provider trait, path segments, values, `DslSnapshotDetailsProvider`); details no longer knows the tree, so there is no cycle.

## Dependents changed
- `✏️s/🔌️plugins/🗄️stdio/Cargo.toml` workspace members; `…/🧬️contract/📦️packages/🦀️rust/Cargo.toml` dependency.
- `…/🧬️contract/🦀️.rs`: `editing::` now re-exports the tree symbols from the new crate (plus `editing::artifact_tree_view`); the 80+ editors keep calling `editing::render_artifact_tree_snapshot` and `editing::check_artifact_tree_contract` unchanged.
- Details: removed the two `mod`/`pub use` pairs from `🦀️.rs` and the two `include!` plus one import from `🧪️tests/🔬️unit/🦀️.rs`.
- `📋️build-owners.json` gains the new owner; `Cargo.lock` of the stdio workspace picked up the crate (other locks refresh on their next `repo cargo`).
- The norm `outliner` `render_artifact_tree` is an unrelated function of the same name.

## Results
Commands need `--manifest-path <repo>/✏️s/🔌️plugins/🗄️stdio/Cargo.toml`, since the stdio directory is its own nested workspace.
- `check -p details -p artifact-tree-view --tests`: rc=0, so the cargo unit gate accepted both crates under its source boundary.
- `test` on both crates: rc=0. artifact-tree-view 12 passed, details 34 passed.
- First test run failed two spec laws in the moved code, fixed in the new crate: the schema-subset filter looked for `/subsets/` although the directory is `🪆️subsets`, and the dwg opaque exception was obsolete because the ac1024 dwg snapshot schema is now typed (`DwgLogicalDrawing`); the exception and its check were removed.
- Removed the unused `PREVIEW_VISITS` constant and one needless path qualification.
