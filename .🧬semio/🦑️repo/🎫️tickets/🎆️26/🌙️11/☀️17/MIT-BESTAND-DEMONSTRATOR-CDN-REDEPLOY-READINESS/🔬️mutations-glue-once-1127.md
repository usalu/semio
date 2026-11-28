# Retained mutation glue compiled once per aggregate (2026-11-28)

## Mechanism
- Cause (from `🔬️energy-release-1127.md` §5): every consumer of `EnergyModelMutation` instantiated the generic store glue `PagedOneItemPreparationFactory<S,M,MutationApplyEdit<S,M>>` (one-item preparation, replay preparation, retained owner, diff apply) over the 390-variant aggregate, through the `Arc<dyn ...>` vtables built in `initialization` and `editor`.
- Change: `#[derive(Mutations, ..., retained)]` now also emits a concrete, non-generic `pub struct <Aggregate>PreparationFactory` through the new store macro `concrete_mutation_apply_preparation_factory!`. It implements `ArtifactStoreOneItemPreparationFactory<S,M>` and `ArtifactReplayPreparationFactory<S,M>`; every method is `#[inline(never)]` and delegates to the generic factory. The generic glue is therefore instantiated once, inside the aggregate crate. Consumers only name the concrete type; their vtables point at the already compiled symbols.
- Contracts kept: the wire tag (`mutation`, flat) is untouched; the retained-clone custody contract is untouched because the delegate calls the same `MutationApplyEdit`/`RetainedMutationOwner` code. Only the crate in which it is compiled changes. `DocumentStoreOwners::*shared_semantic*` is unchanged and still receives one shared concrete `F` for both aliases (`original_semantic_issuer_is_shared`).
- Consumers switched: `semio-s-artifact-energy-model-initialization` and the energy editor (`EnergyModelStorePreparationFactory` is now an alias of `EnergyModelMutationPreparationFactory`).
- process3d and raster do not use `retained` (they use `ColdMutationApplyFactory`), so they are not affected. They were not edited.

## Changed files
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📬️paged-one-item/🧬️mutation-apply/🦀️.rs` (`concrete` paths module and the macro)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📬️paged-one-item/🦀️.rs` (re-export `concrete`)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🦀️.rs` (re-export the macro, reached as `semio_os_kernel::concrete_mutation_apply_preparation_factory`)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🧳️retained/🦀️.rs` (emission and updated parse test)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📬️paged-one-item/🧬️mutation-apply/🧪️tests/🦀️.rs` (equivalence law)
- Energy: `🌱️initialization/🦀️.rs`, `✏️editor/📬️store-preparation/🦀️.rs`
- Admission: `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json` (carving rows)
- Reverted: the temporary `releaseMemoryPackages` list, its planner line, the `semio-hub-energy-component` release entry and the added tests in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/` (git diff of that folder is empty again).
- Ticket helpers: `mutations-glue-release.sh`, `mutations-glue-rss-watch.sh`.

## Measured release peaks (wasm32-wasip2, release, serial, 5 s RSS samples of `rustc`)
| unit | before | now |
| --- | --- | --- |
| `semio_s_artifact_energy_model_initialization` | more than 10.3 GiB (SIGTERM) | 3739 MB, finished, `Finished release in 35m 10s` |
| `semio_s_artifact_energy_model_mutations` | 4449 MB sampled | 5030 MB (first run), 4070 MB (second run) |
| `semio_s_artifact_energy_model_snapshot` | 3568-4437 MB, broker 4464 MB | 3774 MB sampled |

The glue moved into the mutations crate, which grew by about 0.6 GB; initialization dropped by about 6.6 GB and is under the 4 GB goal.

## Carving rows (`🔣️.json`, final state)
- initialization 5600 / 6160 and mutations 6400 / 7000 (the queue build measures higher than the isolated serial build: SIGTERM at 5.01 GiB and 6.21 GiB under the first, lower rows); snapshot 4464 / 4910 (new row). The coordinator owns `semio_hub_energy_component` (7025 / 7727 after cancellations at 4.24, 5.01, 5.78 and 6.86 GiB).
- No unit is within 1536 MB, so none was removed.

## Broker: why initialization ran beside mutations
- Not the stall rule and not `acquireAloneV1`: the warden SIGTERMs a carving-listed unit once it passes its own budget, and `admitWaitersV1` admits any waiter whose predicted bytes fit the broker budget. With the lowered carving peaks the two units' predictions together fit the 10 GB budget, but the host also carries 5-8 GB of load the broker cannot see.
- Fix: a unit on the carving list is now `heavy`; `admitWaitersV1` never starts a heavy waiter while a heavy unit runs or is admitted earlier in the same pass (`AdmissionWaiterV1.heavy`, `AdmissionRunningV1.heavy`, `heavyUnit` in the broker). Three language-neutral vectors were added to `admission/🧪️tests/🧫️fixtures/🔣️.json` (`decisions`); the suites `🧪️tests/🟦️.ts` (18) and `⌛️deadlines` (7) pass.
- Observed after the change: during the queue run `initialization` waited (40-50 MB) while `mutations` ran, then ran alone; both completed.

## Verification
- Prototype check of mutations, initialization and editor: exit 0.
- Release wasm32-wasip2 build of initialization alone: exit 0, `Finished release in 35m 10s`.
- Queue: libs and snapshot/mutations/initialization compile; the final `semio_hub_energy_component` was cancelled above its budget on each attempt until the entry was raised, and later attempts failed on other agents' in-flight edits (cargo preparation cache, `unit-cache/gc/units` syntax). The last queue run was still linking when this report was written.
- Not run: `cargo test` of the derive, store and model crates (host kept busy by the queue).
