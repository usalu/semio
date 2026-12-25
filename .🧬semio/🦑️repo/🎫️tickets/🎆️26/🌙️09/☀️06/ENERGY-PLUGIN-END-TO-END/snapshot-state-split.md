# Splitting energy-model-snapshot-state, 2026-12-24 (first update, not the running build)

By reading only; nothing edited, nothing built. `SN` = `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot`, `ST` = `SN/🧳️state`.

## Recorded wasm32 peaks (MB)
Lane file `~/.l/3f08/x/p-16c1dec9/m/u/c/*.peak`. Library budget 1536.

| crate (`semio_s_artifact_energy_model_…`) | peak |
| --- | --- |
| mutations | 3445 |
| snapshot_state | 2922 |
| snapshot | 2072 |
| diff | 1279 |
| viewer | 1195 |
| small mutation crates | about 520 |

`mutations` is larger than the state crate and should be looked at next; it is not covered here.

## What expands in the state crate
Source is small (94 KB, 1,536 lines without tests). The size comes from expansion:

| Source | Count | Generated per item |
| --- | --- | --- |
| `records!` (`ST/🦀️.rs`) | 48 row structs, 264 fields | `Debug, PartialEq, ToValue, NativeReceive, RetireOwned, SnapshotProjection, CanonicalJsonTree` |
| `state_group!` | 8 group structs, mostly `PersistentList<Row>` fields | the same seven |
| `EnergyModelState` | 1 | the same, plus `Clone`, 8 flattened branches |
| `state_patch!` (`ST/🔺️diff`) | 46 patches, 215 fields | `Default, Debug, PartialEq, ToValue, NativeReceive, RetireOwned, CanonicalJsonTree`, then `retained_empty_option_patch!` and `retained_row_patch!` |
| `EnergyModelStatePatch` | 1 patch, 8 fields | `Default, Debug, PartialEq, ToValue, RetireOwned`, both patch macros |

The two heavy generators, judged by what they emit:
- `retained_row_patch!` (framework `📡️replication/🎮️mutation/🧳️retained/🩹️patch`): per patch a module with a `Fields` state machine whose demand, advance, take and close methods repeat a block **per field**. 47 expansions over 223 fields.
- `SnapshotProjection` (`🌱️value/✨️derive/📽️projection`): per type a cursor struct, field enums, a state machine and `Drop`. 57 expansions.

Not measured: the share of each derive. Reading cannot give it.

## Why the split is possible without touching the framework
- **Orphan rule:** everything the patch macros implement has the patch or the generated `Fields` as `Self` (`RetainedPatchEmpty`, `RetainedRowPatch<Row>`, `RetainedRowPatchFields<Row, Patch>`, `RetainedDiffFragment<Row>`, `Drop`). So patches may live in another crate than their rows.
- **Visibility:** the patch code reads `row.$field`; all row fields are already `pub`.
- **Derives** stay with their type: a row and its seven derives move together.
- **Row domains are independent:** rows use ids, scalars and engine-model types, never a row of another group. Domain crates have no edges between each other and build in parallel.
- **Stay in the root state crate:** `EnergyModelState`, `👁️read` (inherent `impl EnergyModelState`, `EnergySceneModel` for the view) and `🪡️fields` (generic; its `EntityRow` trait is local, so implementing it there for rows of other crates is allowed).
- **Untouched framework items:** the five value derives and the two patch macros. BIM builds on them.

## Proposal
Names continue `semio-s-artifact-energy-model-snapshot-state-…`; folders under `ST`.

| Domain folder | Types (with group) | Fields | Patches / patch fields |
| --- | --- | --- | --- |
| `🪪️identity` | 3 | 8 | 2 / 8 |
| `🧊️geometry` | 9 | 49 | 7 / 40 |
| `🧱️materials` | 5 | 30 | 4 / 26 |
| `🔌️loads` | 8 | 47 | 7 / 40 |
| `🎚️controls` | 6 | 30 | 5 / 25 |
| `⚙️systems` | 6 | 25 | 5 / 21 |
| `🔋️generation` | 8 | 40 | 7 / 33 |
| `📤️outputs` (with schedules) | 11 | 35 | 9 / 22 |

Target crates:
- Rows: `…-state-identity`, `-geometry`, `-materials`, `-loads`, `-controls`, `-systems`, `-generation`, `-outputs`. Each holds its records and its `state_group!`, so `PersistentList<Row>` code is generated beside the row.
- Patches: in `<domain>/🔺️diff`, crate `…-state-<domain>-diff`, depending on its row crate, engine model and replication. `StateZoneApply` (`🔺️diff/🚚️apply`) goes to geometry-diff.
- `…-state` (stays): model, views, fields; depends on the 8 row crates and re-exports them (`pub use …::*`), so `snapshot::state::StateZone` does not change.
- `…-state-diff`: `EnergyModelStatePatch` and `🌳️branches`; depends on state and re-exports the 8 patch crates.

Small domains may be merged after measuring (identity into outputs, materials into geometry); 16 new crates is the upper end.

Who has to change: only two places. `SN/🦀️.rs` exposes `state` as a module that re-exports `…-state` and `…-state-diff as diff`; `🧬️schema/🔺️diff/🧬️original` keeps its `native_state::diff` path through that, or depends on `…-state-diff`. No other non-test file under the energy plugin names a row patch.

Rough size, assuming memory follows expanded code and a 0.5 GB floor (the small energy crates): 2.4 GB above the floor over 16 parts is about 0.65 GB on average, under 1 GB for geometry and loads. This is an estimate, not a result.

## energy-model-snapshot (2072 MB)
It holds two independent families: the numerical `🧊️reference` snapshot (27 KB, `ArtifactSchema` and the codecs over the engine model) and `🧬️original` (six derives, carrier, genesis, pack). `reference` uses `state` and root constants but not `original`; `carrier` calls into `reference` (`to_reference`, `from_reference`), so the edge is original → reference.
- Cut: `…-snapshot-reference` (folder `SN/🧊️reference`), with the constants it reads from the crate root moved there and re-exported. `snapshot` stays as facade, paths unchanged.
- `carrier`'s methods are inherent on the original type and stay with it.
- Whether this alone gets both halves under 1.2 GB is not known. If `original` stays high, `🧬️original/🌱️genesis` is the next cut.

## Order
1. Move `🔺️diff` out as one crate `…-state-diff` (no row moves). Build, read both `.peak` files. This measures rows against patches with one change.
2. If patches are still over 1.2 GB, cut them by domain. The rows do not have to be split for this.
3. If rows are over 1.2 GB, cut rows by domain: geometry and loads first, measure, then the rest.
4. Split `snapshot-reference`.
5. Per new crate: `Cargo.toml` `members` and `[workspace.dependencies]` of the artifact, `ENERGY_MODEL_PACKAGES` in its `📜️script.ts`, `📋️build-owners.json`, `repo dependencies lock` (artifact and hub).

## Risks
- The estimate may be wrong: `PersistentList<Row>` and `SealedShared<Group>` are generic, and their code is generated where first used. It can move to `…-state` or to consumers (`mutations` is already at 3445 MB). Read `mutations` and `diff` peaks after each step.
- The broker sizes a new crate from no history; the first build of each may be admitted badly.
- `diff` is at 1279 MB: keep the patches in their own crates, not inside `diff`.
- Not checked: whether any derive output or test depends on the crate or module path (type names in schema identity, fixtures).
- Tests under `ST/🧪️tests`, `🪡️fields/🧪️tests`, `👁️read/🧪️tests` use items of rows and patches together; they need dev-dependencies on the new crates.
- The local macros `records!`, `state_group!`, `state_patch!` are repeated per crate or mounted from one file with `#[path]`.
- More crates mean more serial work in the memory broker and longer manifests; wall time was not estimated.
- Folder names and emojis in the table are proposals; check them against the taxonomy before creating them.
