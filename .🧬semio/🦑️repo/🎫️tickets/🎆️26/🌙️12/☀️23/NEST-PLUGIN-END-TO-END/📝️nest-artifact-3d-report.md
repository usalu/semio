# nest-artifact-3d report

## State 2026-12-24, 19:40 (supersedes the sections below)

- Native: the whole 3D workspace builds with its test targets; the 9 test binaries give 90 passed, 0 failed (`🗑️generated/nest3d-test2.log`, binaries run outside the lock). Build: `sh nest-locked.sh build --tests --keep-going --workspace --message-format=json-render-diagnostics --manifest-path <3d>/Cargo.toml`.
- Engine: `sh nest-locked.sh test --lib --no-fail-fast -p semio-s-plugin-nest-spatial -p semio-s-plugin-nest-solid -p semio-s-plugin-nest-foundation --manifest-path ✏️s/🔌️plugins/🪺️nest/Cargo.toml`: 44 passed, 0 failed, 6 ignored (41 of them spatial).
- Fixture oracles (`🔮️oracles/🐍️.py mutations`, `🔮️oracles/🟨️.cjs`): 16 of 16 each.
- Run job publishes the layout as operations of at most 4096 bytes (`set-placements`, then `move-placements`), at most 128 KiB per tick, restating until the last one is lent.
- wasm32-wasip2: not verified. The one run failed outside nest (schema-document index shard absent at that moment, `semio-ui-layout` half edited).
- Hub composition is wired; `🌎️hub/Cargo.lock` is not updated (a foreign `dwg-prototype` member manifest is missing), so the composition was not compiled.
- Inline mesh: a grid of 20000 triangles encodes to 180281 bytes, 40000 exceeds the 258048 byte operation ceiling. STL/OBJ import creates one `create-part` without its own size check.
- Local stand-in to delete when the original arrives: `🔌️plugin/🪟️window-kits/📈️chart/🦀️.rs`.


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
