# FEM 3D persisted footprint vertex identity audit

Read-only inventory, 2026-12-17. All paths below are relative to `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/` unless otherwise stated. The model and mutations are owned by the parallel implementation.

## Canonical shape and atomic change

* `🌐️any/🧬️schema/🏗️structure/🦀️.rs` defines `FemSolid` with `outline: Vec<[f64; 2]>` and `holes: Vec<Vec<[f64; 2]>>`. Its `DslRecord`, `ToValue`, `FromValue` and `CanonicalJsonTree` derivations make this both the DSL and canonical value/JSON representation; coordinates currently carry no durable vertex identifier. The SQL row primary key and ring ordinal are not an authored semantic identifier.
* Update the model together with `🌐️any/🧬️schema/🔣️.json`, `🌐️any/🧬️schema/📸️snapshot/🔣️.json`, root and snapshot `🔗️.graphql`, snapshot `🟦️.ts` interface and `parseSchemaRecord` shape, and `🌐️any/🧬️schema/🛰️.proto` (`FemPoint2`/`FemRing2`), plus the matching mutation schema/bindings in `🕸️mesh/🧬️schema/🧬️mutations` (create, replace, change and diff). Inspect all uses of FemPoint2 before changing its meaning, as other structures may share it.
* `🕸️mesh/🧬️schema/🧬️mutations/🩹️change-solid/🦀️.rs` and `🌐️any/🧬️schema/🔺️diff/🦀️.rs` currently operate on coordinate rings and ordinal-addressed vertices. Insert/remove, move, guarded apply, diff and inverse must retain preexisting IDs, create IDs at the owning authoring boundary, and restore the exact removed ID on undo. Scene targets currently use flattened ordinals and require a coordinated consumer change. Face/edge ordinals and topology remapping are separate references that must remain coherent.

## Real snapshot custody and limits

`🌐️any/🧬️schema/📸️snapshot/native.rs` has `receive_authoring`, `from_reference`, paid `validate_authoring`, and `Fem3dReceiving::{admit,demands,advance}` plus close. `record.rs` delegates the solids field to `DslField` including controlled traversal. Extend the actual bounded receiving, allocation, copied-string, validation and retirement paths; do not smuggle a bulk unmetered scan or drop into a step. `identity-index.rs` currently indexes document entity and load identities, not footprint vertices; its 64,000-identity limit cannot be presumed to cover new vertex IDs. Define the intended uniqueness domain and account new entries, comparisons, memory and cancellation there or in a properly paid owner. `cold-tests.rs` and `original-receiving-tests.rs` cover source binding, quotas, zero grants, cancellation and ownership; extend them for duplicate IDs across outline/hole and incremental close. Verify string/segment and total-length limits against the exact chosen canonical identity format and wire parser, rather than assuming ordinals imply a bounded string.

## SQLite representation and independent reader

`🌐️any/🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql` has separate `fem3d_outline_vertex` and `fem3d_hole_vertex` tables, each with integer storage `id`, parent, ordinal, coordinates and exact float-bit columns. `🦀️.rs` performs paid per-row output; `🟦️.ts` independently checks schema/column shape, ordered rows and reconstructs coordinate arrays with checkpoints. A durable identity column, reader/writer, statement widths/indices, DDL, snapshots and shared fixture must change together. Preserve exact IEEE bits and empty rings. Per-table SQL UNIQUE indexes alone cannot enforce a single namespace across outline and hole tables; receiver validation must cover the selected namespace. `🧪️tests/🔣️.json` is not the fixture path: the shared fixture is `🧪️tests/🧫️fixtures/🔣️.json`; both Rust and TypeScript tests construct state from it and contain additional inline coordinate assumptions.

## Focused existing test gates

These commands identify existing focused targets; they were not run during this read-only audit. Use the repository tool interface where available, and a separately coordinated target/build cache for native fallback, not shared build lanes:

```text
cargo test -p semio-s-artifact-fem-3d-model --test original_fem_receiving
cargo test -p semio-s-artifact-fem-3d-model --test cold_reference_graph
cargo test -p semio-s-artifact-fem-3d-io sqlite_snapshot
bun test ./✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts
```

The Bun SQLite suite is the independent implementation: it covers DDL shape, round trips, ordinals, malformed rows, cancellation and resource frontiers. Extend it to assert exact durable IDs across both tables, malformed/duplicate IDs, independent edits, reordering and bit-exact coordinates. Extend a neutral fixture with distinct vertices at equal coordinates, multiple solids, holes, insert/remove and inverse. Existing Rust fixtures also contain inline struct literals and must be found with `rg` in addition to JSON inventory below.

## Parsed JSON fixture inventory

The following files under the 3D artifact contain at least one parsed object whose `outline` and `holes` values are both arrays, as observed on 2026-12-17. This is a conservative structural inventory of fixture/snapshot/example content, not a claim that every file is a canonical persisted document. Schema definitions, inline Rust/TS fixtures and representations outside the 3D artifact are not covered. Review each against the decided shape; do not blindly rewrite unrelated objects. Count: 296.

- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎮️commands/〰️add-face-load/🧪️tests/🧫️fixtures/🔣️faces.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎮️commands/🗂️remove-selection/🧪️tests/🧫️fixtures/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎮️commands/🧊️add-solid/🧪️tests/🔬️unit/🔣️polygon.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/🧪️tests/🧫️fixtures/🏋️mutate-fem3d-1-any-load/🧊️steel-frame.snapshot.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/🧪️tests/🧫️fixtures/📈️mutate-fem3d-1-any-analysis/🧊️steel-frame.snapshot.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/🧪️tests/🧫️fixtures/🔄️round-trips-the-committed-document/🧊️steel-frame.snapshot.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/🧪️tests/🧫️fixtures/🕸️mutate-fem3d-1-any-mesh/🧊️steel-frame.snapshot.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/🧪️tests/🧫️fixtures/🛡️mutate-fem3d-1-any-boundary/🧊️steel-frame.snapshot.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/🧪️tests/🧫️fixtures/🧬️document-admission/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/🧪️tests/🧫️fixtures/🧱️mutate-fem3d-1-any-material/🧊️steel-frame.snapshot.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/⚖️change-load-case-self-weight/⏭️after.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/⚖️change-load-case-self-weight/⏮️before.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/✂️delete-combination/⏭️after.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/✂️delete-combination/⏮️before.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/➕️add-load/⏭️after.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/➕️add-load/⏮️before.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/➖️remove-load/⏭️after.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/➖️remove-load/⏮️before.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🏋️mutate-fem3d-1-load/🧊️steel-frame.snapshot.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🏷️change-load-case-name/⏭️after.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🏷️change-load-case-name/⏮️before.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/📋️create-load-case/⏭️after.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/📋️create-load-case/⏮️before.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🔁️replace-combination/⏭️after.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🔁️replace-combination/⏮️before.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🔁️replace-load/⏭️after.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🔁️replace-load/⏮️before.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🔗️create-combination/⏭️after.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🔗️create-combination/⏮️before.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🗑️delete-load-case/⏭️after.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🗑️delete-load-case/⏮️before.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/⚖️change-load-case-self-weight/🏗️hall/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/⚖️change-load-case-self-weight/🏗️hall/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/⚖️change-load-case-self-weight/🚨️sw/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/⚖️change-load-case-self-weight/🚨️sw/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/✂️delete-combination/🏗️hall-cut-qp-ebd806/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/✂️delete-combination/🏗️hall-cut-qp-ebd806/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/✂️delete-combination/🚨️no/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/✂️delete-combination/🚨️no/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/➕️add-load/⏸️dup-load-id-4f4a0a/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/➕️add-load/⏸️dup-load-id-4f4a0a/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/➕️add-load/🏗️hall-adds-udl-e345cb/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/➕️add-load/🏗️hall-adds-udl-e345cb/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/➕️add-load/🏠️lays/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/➕️add-load/🏠️lays/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/➕️add-load/🚨️no-such-member-3fe6e9/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/➕️add-load/🚨️no-such-member-3fe6e9/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/➖️remove-load/🏗️hall-cut-wind-6cf528/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/➖️remove-load/🏗️hall-cut-wind-6cf528/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/➖️remove-load/🚨️no-such-load-5bab2d/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/➖️remove-load/🚨️no-such-load-5bab2d/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/🏷️change-load-case-name/🏗️hall/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/🏷️change-load-case-name/🏗️hall/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/📋️create-load-case/🏗️hall/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/📋️create-load-case/🏗️hall/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/📋️create-load-case/🚨️dangling/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/📋️create-load-case/🚨️dangling/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/🔁️replace-combination/🏗️hall/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/🔁️replace-combination/🏗️hall/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/🔁️replace-load/🏗️hall-retunes-wx-a635fe/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/🔁️replace-load/🏗️hall-retunes-wx-a635fe/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/🔗️create-combination/🏗️hall/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/🔗️create-combination/🏗️hall/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/🔗️create-combination/🚨️dangling/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/🔗️create-combination/🚨️dangling/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-load-case/⛓️dead-in-combos-e73167/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-load-case/⛓️dead-in-combos-e73167/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-load-case/🏗️hall/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-load-case/🏗️hall/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-load-case/📍️removes-a-middle-row/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-load-case/📍️removes-a-middle-row/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-load-case/🚨️no-such-case-ef1fde/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-load-case/🚨️no-such-case-ef1fde/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🩹️change-combination-name/⏭️after.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🩹️change-combination-name/⏮️before.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🩹️change-combination-term/⏭️after.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🩹️change-combination-term/⏮️before.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🩹️change-load/⏭️after.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🏋️load/🧪️tests/🧫️fixtures/🩹️change-load/⏮️before.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/📈️analysis/🧪️tests/🧫️fixtures/🎛️update-analysis-settings/⏭️after.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/📈️analysis/🧪️tests/🧫️fixtures/🎛️update-analysis-settings/⏮️before.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/📈️analysis/🧪️tests/🧫️fixtures/📈️mutate-fem3d-1-analysis/🧊️steel-frame.snapshot.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/📈️analysis/🧪️tests/🧫️fixtures/🧬️mutations/🎛️update-analysis-settings/⏸️same/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/📈️analysis/🧪️tests/🧫️fixtures/🧬️mutations/🎛️update-analysis-settings/⏸️same/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/📈️analysis/🧪️tests/🧫️fixtures/🧬️mutations/🎛️update-analysis-settings/🏗️hall/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/📈️analysis/🧪️tests/🧫️fixtures/🧬️mutations/🎛️update-analysis-settings/🏗️hall/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/📈️analysis/🧪️tests/🧫️fixtures/🧬️mutations/🎛️update-analysis-settings/🧨️zero/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/📈️analysis/🧪️tests/🧫️fixtures/🧬️mutations/🎛️update-analysis-settings/🧨️zero/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/📈️analysis/🧪️tests/🧫️fixtures/🧮️solves-fem3d-1-benchmarks/🧊️steel-frame.snapshot.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/📈️analysis/🧪️tests/🧫️fixtures/🧱️solves-fem3d-1-solid/🧱️prismatic-solid-column.snapshot.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/♻️replace-element/⏭️after.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/♻️replace-element/⏮️before.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/⚪️create-node/⏭️after.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/⚪️create-node/⏮️before.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/✂️delete-section/⏭️after.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/✂️delete-section/⏮️before.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/📏️replace-section/⏭️after.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/📏️replace-section/⏮️before.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/📐️create-section/⏭️after.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/📐️create-section/⏮️before.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🔁️replace-node/⏭️after.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🔁️replace-node/⏮️before.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🔄️replace-solid/⏭️after.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🔄️replace-solid/⏮️before.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🔄️replace-solid/🩹️oracle.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🕳️delete-node/⏭️after.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🕳️delete-node/⏮️before.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🕸️mutate-fem3d-1-mesh/🧊️steel-frame.snapshot.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🗑️delete-element/⏭️after.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🗑️delete-element/⏮️before.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🚫️delete-solid/⏭️after.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🚫️delete-solid/⏮️before.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧊️create-solid/⏭️after.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧊️create-solid/⏮️before.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧊️create-solid/🩹️oracle.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧩️create-element/⏭️after.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧩️create-element/⏮️before.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/♻️replace-element/⏸️same-element-61adb2/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/♻️replace-element/⏸️same-element-61adb2/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/♻️replace-element/🏗️hall-strut-d0e4b7/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/♻️replace-element/🏗️hall-strut-d0e4b7/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/♻️replace-element/🚨️dangling-sec-70b168/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/♻️replace-element/🚨️dangling-sec-70b168/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/♻️replace-element/🪪️renames-brace-219be2/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/♻️replace-element/🪪️renames-brace-219be2/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/⚪️create-node/🏗️hall-new-node-b26700/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/⚪️create-node/🏗️hall-new-node-b26700/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/⚪️create-node/🚨️dup-node-id-86f2e1/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/⚪️create-node/🚨️dup-node-id-86f2e1/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/✂️delete-section/⛓️purlin-in-use-99eb01/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/✂️delete-section/⛓️purlin-in-use-99eb01/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/✂️delete-section/🏗️hall-cut-shs-d44b9e/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/✂️delete-section/🏗️hall-cut-shs-d44b9e/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/✂️delete-section/📍️removes-a-middle-row/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/✂️delete-section/📍️removes-a-middle-row/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/✂️delete-section/🚨️no-such-section-50d29b/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/✂️delete-section/🚨️no-such-section-50d29b/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/📏️replace-section/⏸️same-section-d1d013/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/📏️replace-section/⏸️same-section-d1d013/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/📏️replace-section/🏗️hall/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/📏️replace-section/🏗️hall/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/📏️replace-section/🧨️negative-iy-d4e0a8/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/📏️replace-section/🧨️negative-iy-d4e0a8/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/📏️replace-section/🪪️renames-purlin-dfe160/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/📏️replace-section/🪪️renames-purlin-dfe160/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/📐️create-section/🏗️hall-new-beam-251a92/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/📐️create-section/🏗️hall-new-beam-251a92/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/📐️create-section/🚨️dup-section-id-a76686/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/📐️create-section/🚨️dup-section-id-a76686/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/📐️create-section/🧨️zero-area-475a19/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/📐️create-section/🧨️zero-area-475a19/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🔁️replace-node/🏗️hall-lifts-ridge-746bae/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🔁️replace-node/🏗️hall-lifts-ridge-746bae/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🔄️replace-solid/⏸️same-solid-8ad12c/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🔄️replace-solid/⏸️same-solid-8ad12c/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🔄️replace-solid/⏸️same-solid-8ad12c/🦠️mutation/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🔄️replace-solid/🏗️hall-thick-raft-cddc0f/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🔄️replace-solid/🏗️hall-thick-raft-cddc0f/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🔄️replace-solid/🏗️hall-thick-raft-cddc0f/🔺️diff/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🔄️replace-solid/🏗️hall-thick-raft-cddc0f/🦠️mutation/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🔄️replace-solid/📐️zero-height-2b131a/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🔄️replace-solid/📐️zero-height-2b131a/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🔄️replace-solid/📐️zero-height-2b131a/🦠️mutation/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🔄️replace-solid/📚️thickens/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🔄️replace-solid/📚️thickens/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🔄️replace-solid/📚️thickens/🔺️diff/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🔄️replace-solid/📚️thickens/🦠️mutation/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🔄️replace-solid/🚨️dangling-mat-9c89da/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🔄️replace-solid/🚨️dangling-mat-9c89da/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🔄️replace-solid/🚨️dangling-mat-9c89da/🦠️mutation/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🔄️replace-solid/🪪️renames-apron-7bfadd/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🔄️replace-solid/🪪️renames-apron-7bfadd/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🔄️replace-solid/🪪️renames-apron-7bfadd/🦠️mutation/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🕳️delete-node/🏗️hall-cut-node-8350fd/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🕳️delete-node/🏗️hall-cut-node-8350fd/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🕳️delete-node/📍️removes-a-middle-row/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🕳️delete-node/📍️removes-a-middle-row/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🕳️delete-node/🚨️no-such-node-4027a8/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🕳️delete-node/🚨️no-such-node-4027a8/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-element/⛓️rafter-under-udl-e0342d/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-element/⛓️rafter-under-udl-e0342d/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-element/🏗️hall-cut-tie-c268d4/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-element/🏗️hall-cut-tie-c268d4/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-element/📍️removes-a-middle-row/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-element/📍️removes-a-middle-row/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-element/🚨️no-such-element-eb788c/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-element/🚨️no-such-element-eb788c/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🚫️delete-solid/⛓️raft-under-load-e4ea39/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🚫️delete-solid/⛓️raft-under-load-e4ea39/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🚫️delete-solid/🏗️hall-cut-apron-6c79d3/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🚫️delete-solid/🏗️hall-cut-apron-6c79d3/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🚫️delete-solid/📍️removes-a-middle-row/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🚫️delete-solid/📍️removes-a-middle-row/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🚫️delete-solid/🚨️no-such-solid-f08d23/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🚫️delete-solid/🚨️no-such-solid-f08d23/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🚫️delete-solid/🚫️removes/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🧊️create-solid/🏗️hall-new-slab-d79da4/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🧊️create-solid/🏗️hall-new-slab-d79da4/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🧊️create-solid/🏗️hall-new-slab-d79da4/🔺️diff/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🧊️create-solid/🏗️hall-new-slab-d79da4/🦠️mutation/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🧊️create-solid/🏠️appends/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🧊️create-solid/🏠️appends/🔺️diff/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🧊️create-solid/🏠️appends/🦠️mutation/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🧊️create-solid/📐️sliver-outline-316a7c/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🧊️create-solid/📐️sliver-outline-316a7c/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🧊️create-solid/📐️sliver-outline-316a7c/🦠️mutation/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🧊️create-solid/🚨️dangling-mat-1ebd78/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🧊️create-solid/🚨️dangling-mat-1ebd78/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🧊️create-solid/🚨️dangling-mat-1ebd78/🦠️mutation/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🧩️create-element/🏗️hall-new-tie-074a69/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🧩️create-element/🏗️hall-new-tie-074a69/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🧩️create-element/🚨️dangling-start-ab4132/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🧩️create-element/🚨️dangling-start-ab4132/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🧭️move-selection/🏗️hall/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🧭️move-selection/🏗️hall/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🧭️move-selection/🫓️flattens/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🧭️move-selection/🫓️flattens/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🩹️change-solid/⏸️same/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🩹️change-solid/⏸️same/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🩹️change-solid/⚗️invalid/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🩹️change-solid/⚗️invalid/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🩹️change-solid/⛔️missing/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🩹️change-solid/⛔️missing/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🩹️change-solid/📐️geometry/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🩹️change-solid/📐️geometry/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🩹️change-solid/🩹️changes/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧬️mutations/🩹️change-solid/🩹️changes/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧭️intent/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧭️move-selection/⏭️after.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🧭️move-selection/⏮️before.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🩹️change-element/⏭️after.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🩹️change-element/⏮️before.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🩹️change-node/⏭️after.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🩹️change-node/⏮️before.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🩹️change-section/⏭️after.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🩹️change-section/⏮️before.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🩹️change-solid/⏭️after.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh/🧪️tests/🧫️fixtures/🩹️change-solid/⏮️before.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🛡️boundary/🧪️tests/🧫️fixtures/🔁️replace-support/⏭️after.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🛡️boundary/🧪️tests/🧫️fixtures/🔁️replace-support/⏮️before.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🛡️boundary/🧪️tests/🧫️fixtures/🗑️delete-support/⏭️after.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🛡️boundary/🧪️tests/🧫️fixtures/🗑️delete-support/⏮️before.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🛡️boundary/🧪️tests/🧫️fixtures/🛡️create-support/⏭️after.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🛡️boundary/🧪️tests/🧫️fixtures/🛡️create-support/⏮️before.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🛡️boundary/🧪️tests/🧫️fixtures/🛡️mutate-fem3d-1-boundary/🧊️steel-frame.snapshot.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🛡️boundary/🧪️tests/🧫️fixtures/🧬️mutations/🔁️replace-support/⏸️same/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🛡️boundary/🧪️tests/🧫️fixtures/🧬️mutations/🔁️replace-support/⏸️same/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🛡️boundary/🧪️tests/🧫️fixtures/🧬️mutations/🔁️replace-support/🏗️hall/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🛡️boundary/🧪️tests/🧫️fixtures/🧬️mutations/🔁️replace-support/🏗️hall/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🛡️boundary/🧪️tests/🧫️fixtures/🧬️mutations/🔁️replace-support/🚨️dangling/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🛡️boundary/🧪️tests/🧫️fixtures/🧬️mutations/🔁️replace-support/🚨️dangling/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🛡️boundary/🧪️tests/🧫️fixtures/🧬️mutations/🔁️replace-support/🪪️renames/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🛡️boundary/🧪️tests/🧫️fixtures/🧬️mutations/🔁️replace-support/🪪️renames/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🛡️boundary/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-support/🏗️hall/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🛡️boundary/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-support/🏗️hall/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🛡️boundary/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-support/📍️removes-a-middle-row/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🛡️boundary/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-support/📍️removes-a-middle-row/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🛡️boundary/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-support/🚨️no/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🛡️boundary/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-support/🚨️no/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🛡️boundary/🧪️tests/🧫️fixtures/🧬️mutations/🛡️create-support/🏗️hall/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🛡️boundary/🧪️tests/🧫️fixtures/🧬️mutations/🛡️create-support/🏗️hall/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🛡️boundary/🧪️tests/🧫️fixtures/🧬️mutations/🛡️create-support/🚨️dangling/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🛡️boundary/🧪️tests/🧫️fixtures/🧬️mutations/🛡️create-support/🚨️dangling/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🛡️boundary/🧪️tests/🧫️fixtures/🩹️change-support/⏭️after.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🛡️boundary/🧪️tests/🧫️fixtures/🩹️change-support/⏮️before.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🧱️material/🧪️tests/🧫️fixtures/🌱️create-material/⏭️after.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🧱️material/🧪️tests/🧫️fixtures/🌱️create-material/⏮️before.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🧱️material/🧪️tests/🧫️fixtures/🔁️replace-material/⏭️after.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🧱️material/🧪️tests/🧫️fixtures/🔁️replace-material/⏮️before.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🧱️material/🧪️tests/🧫️fixtures/🗑️delete-material/⏭️after.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🧱️material/🧪️tests/🧫️fixtures/🗑️delete-material/⏮️before.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🧱️material/🧪️tests/🧫️fixtures/🧬️mutations/🌱️create-material/🏗️hall/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🧱️material/🧪️tests/🧫️fixtures/🧬️mutations/🌱️create-material/🏗️hall/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🧱️material/🧪️tests/🧫️fixtures/🧬️mutations/🌱️create-material/🚨️dup/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🧱️material/🧪️tests/🧫️fixtures/🧬️mutations/🌱️create-material/🚨️dup/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🧱️material/🧪️tests/🧫️fixtures/🧬️mutations/🌱️create-material/🧨️nu/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🧱️material/🧪️tests/🧫️fixtures/🧬️mutations/🌱️create-material/🧨️nu/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🧱️material/🧪️tests/🧫️fixtures/🧬️mutations/🔁️replace-material/⏸️same/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🧱️material/🧪️tests/🧫️fixtures/🧬️mutations/🔁️replace-material/⏸️same/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🧱️material/🧪️tests/🧫️fixtures/🧬️mutations/🔁️replace-material/🏗️hall/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🧱️material/🧪️tests/🧫️fixtures/🧬️mutations/🔁️replace-material/🏗️hall/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🧱️material/🧪️tests/🧫️fixtures/🧬️mutations/🔁️replace-material/🧨️negative/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🧱️material/🧪️tests/🧫️fixtures/🧬️mutations/🔁️replace-material/🧨️negative/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🧱️material/🧪️tests/🧫️fixtures/🧬️mutations/🔁️replace-material/🪪️renames/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🧱️material/🧪️tests/🧫️fixtures/🧬️mutations/🔁️replace-material/🪪️renames/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🧱️material/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-material/⛓️glulam/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🧱️material/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-material/⛓️glulam/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🧱️material/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-material/🏗️hall/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🧱️material/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-material/🏗️hall/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🧱️material/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-material/📍️removes-a-middle-row/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🧱️material/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-material/📍️removes-a-middle-row/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🧱️material/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-material/🚨️no/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🧱️material/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-material/🚨️no/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🧱️material/🧪️tests/🧫️fixtures/🧱️mutate-fem3d-1-material/🧊️steel-frame.snapshot.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🧱️material/🧪️tests/🧫️fixtures/🩹️change-material/⏭️after.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🧱️material/🧪️tests/🧫️fixtures/🩹️change-material/⏮️before.json`
