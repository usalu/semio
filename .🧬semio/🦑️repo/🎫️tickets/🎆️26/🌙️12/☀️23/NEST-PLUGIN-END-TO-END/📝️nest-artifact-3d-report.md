# nest-artifact-3d report

Root: `✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d` (own Cargo workspace), crate `semio-s-artifact-nest-3d-schema` at `🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust`.

## Current state (paused 2026-12-24)

- Compiles: `semio-s-artifact-nest-3d-schema` and `-config` libraries (no tests run). `-transient` and `-presence` got missing `DslReceiving`/`RetainedClone` derives afterwards, not yet rebuilt. Older sections below predate this.
- Errors: 56 in `semio-s-artifact-nest-3d` as of the last build of that crate, mostly `✏️editor/🪛️artifact-editor/🦀️.rs` trait bounds (config/transient/presence op codecs and history targets were since added, `Default`, keybinding and `ReplaceContent` fixed; none verified).
- Next: `nest3d-build.sh nest3d build --keep-going --workspace` from the repo root, fix what remains, then `test --no-run` and run tests.

## State: written, NOT compiled

No Rust line of this crate has been compiled or run. The local queue is closed, and `repo fleet run cargo check --on=any` was refused twice (network-volume consent prompt on the fleet store; 8 s fleet observation timeout). There is no `Cargo.lock` yet; `repo cargo --store=shared --configuration=prototype -- update --workspace --manifest-path <3d>/Cargo.toml` has to run once. No rustfmt is installed, so the sources have no syntax check either.

## Verified without compiling

- `python3 🔮️oracles/🐍️.py mutations 🧪️tests/🧫️fixtures/🔣️.json`: 16 cases, 0 failed (independent mutation semantics).
- `node 🔮️oracles/🟨️.cjs <repo root>`: Ajv accepts base, every `after`, every mutation and every leaf payload.
- TypeScript `mutationInputAudit` over the 13 leaf payload schemas: no findings.
- All dependency paths in both manifests exist.

## Contents

- Snapshot, diff, 13 mutations with inverses, JSON schemas, text codec with grammar, pack and op binary codecs with protocol files, SQLite codec with DDL.
- Tests in `🧪️tests/🔬️unit`: fixtures apply and invert exactly, delta round trip and inversion, text/binary/pack/SQLite round trips, Python and CPython-sqlite3 oracles, Ajv oracle, inline mesh size, compiled mutation inputs.
- `meshChild`: schema side only (child field declaration and read admission). Nobody hydrates it until editor and viewer set `Members` and implement `genesis_child_pack`; editors create inline meshes until that is proven.

## Inline mesh limit

One operation may hold 258048 bytes (262144 - 4096). Unmeasured estimate: between 5 000 and 20 000 triangles. The test `an_inline_mesh_part_fits_one_operation_up_to_the_measured_size` prints the real sizes; tighten its assertion to them.

## Missing

- Compile and test run.
- `🔮️oracles/🔣️.json` catalog and per-leaf vector folders, `📚️examples`.
- TypeScript, GraphQL and Proto schema facets and the facet descriptor.
- `ArtifactSqliteSnapshotHost` (native record codec).
- Schema-document index shard: payload schemas are self-contained (only local `$ref`), so it needs no entries for them.
