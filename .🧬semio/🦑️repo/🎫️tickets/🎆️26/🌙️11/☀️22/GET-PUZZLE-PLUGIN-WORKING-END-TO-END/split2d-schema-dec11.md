# Split of the 2D puzzle schema crate (Dec 11)

## Problem
`semio-s-artifact-puzzle-2d-schema` measured 24 files / 269108 B (budget 262144 B / 32 files), which failed `@semio-tech/puzzle-plugin:wasm:prototype`.

## Design
The retained diff (`🔺️diff`: `🦀️.rs`, `🧳️retained/**`) plus its two io mounts (`🚪️io/💾️binary/🔺️diff`, `🚪️io/📝️text/🔺️diff`) moved into the new sibling crate `semio-s-artifact-puzzle-2d-diff` at `...✳️any/🧬️schema/🔺️diff/📦️packages/🦀️rust`, mirroring 3D/5D, which already own a `🔺️diff/📦️packages/🦀️rust` crate (`semio-s-artifact-puzzle-3d-diff`).
Source files did not move (path-attribute carve, like mutations/records/snapshot crates). The new crate keeps the module path `standards::v1::subsets::any::{schema::diff, io::{binary,text}::diff}`, so `crate::...::schema::diff::Puzzle2dDiff` paths in mutation crates stay valid. It depends only on the schema crate (Puzzle2dArtifact, records, snapshot). The schema crate no longer mounts diff or io diff.
Each mirror/lib that used to re-export `schema::diff` (or the `schema::*` glob, which no longer carries `diff`) now re-exports from the diff crate; `io::{binary,text}::diff` consumers (connect-handles crate, `🚪️io/🦀️.rs`) likewise. 18 crates gained the dependency; the retained-diff test crate imports `diff::*` from the new crate.

Not removable: the schema root `🦀️.rs` composes facet leaves with `include_str!("🔺️diff/🦀️.rs")`, which the budget counts, and the diff crate depends on the schema crate (Puzzle2dArtifact), so the leaves cannot move without a cycle (3D differs: its diff crate is the root of the model).

## Results
- Budget checker (limits module, `limitsMeasureCrateV1`, script `split-budget.ts`): schema 23 files / 247425 B (was 269108), diff 10 files / 83906 B; both within 262144 B / 32 files, no excess. Headroom of the schema crate is 14719 B.
- Relocked offline with the pinned cargo: 2D workspace, hub, fixture-sweep, puzzle bridge (each adds `semio-s-artifact-puzzle-2d-diff`; fixture-sweep and bridge also pulled in the pre-existing `semio-os-store-durable-group-commit`).
- `repo ./📜️script.ts verify build-owners sync`: passed, added=4 (the diff crate plus 3 rows from other sessions).

## Touched files (under `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/` unless noted)
- New: `🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/📦️packages/🦀️rust/{Cargo.toml,🦀️.rs}`
- Edited: `Cargo.toml` (member), `📦️packages/🦀️rust/📜️script.ts` (package list), schema crate `🧬️schema/📦️packages/🦀️rust/🦀️.rs` (diff and io mounts removed), `🔺️diff/🧪️tests/🧬️retained/🦀️.rs` and its `Cargo.toml`
- Re-export and dependency edits: 19 `.rs` mounts (2D root `🦀️.rs`, v1 mirror, unit-2 and interaction mirrors, mutations/mut-any crates, connect-handles, prepare, text-inverse, selection, catalog, snapshot retained-clone, `🚪️io/🦀️.rs`) and 18 `Cargo.toml` files
- Locks: 2D `Cargo.lock`, `🌎️hub/Cargo.lock`, `✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock`, `✏️s/🔌️plugins/🧩️puzzle/🏭️bridge/Cargo.lock`
- `📋️build-owners.json` (synced)

## Status of compiler verification
`cargo check -p semio-s-artifact-puzzle-2d-diff -p semio-s-artifact-puzzle-2d-schema` (target `.cache/s/split`, `repo capacity run --memory=5000`) was queued behind other sessions' 6500 MB commands for more than 14 minutes (never admitted; log `🗑️generated/split-check1.log`). Compile, the full workspace check, `puzzle-js:test` and `:publication-authority-audit` are therefore NOT yet verified.
