# Energy Model Initialization Carve, 2026-12-04

Status: DESIGNED, GENERATOR WRITTEN, STATIC DESK-CHECK ONLY. No process other than file reads, searches and python static checks ran; nothing was compiled, type-checked, measured or landed. The stage dir `🗑️generated/e` does not exist yet: `energy-model-carve-stage.py` builds it later (`repo land checkout` plus asserted single-match edits). `python3 -I energy-model-carve-stage.py --dry` applies every edit in memory against the live files and passes (17 files, JSON valid, longest stage path under 256, op-wire path resolves, emojis unique).

## Analysis (by reading)
Crate `semio-s-artifact-energy-model-initialization`: 8,205 MiB, 318 s, 38-line root. Its non-test code instantiates, in one compilation unit, with `S=EnergyModelSnapshot` and `M=EnergyModelMutation` (306 variants):
1. `DocumentStoreOwners<S,M>`: `shared_semantic_source_demands`, `admit_source_constructor_with_shared_semantic_preparation`, `source_birth_bytes`, `from_sources`, `with_batch_digest` (5 functions).
2. `BoundedArtifactRetirementFactory<S>` as `ArtifactOwnedValueRetirementFactory<S>` (7 methods) and `SnapshotRetirementFactory<S>` (5), and `<M>` as `ArtifactOwnedValueRetirementFactory<M>` (7) = 19 trait-method instances. Each body instantiates `OwnedValueRetirementFactory<T>` / `SharedValueRetirementFactory<T>` / `controlled_retirement_birth_bytes::<T>` (about 15 more, all over the 306-variant M or the large S). They become vtables when `from_sources` coerces them to `Arc<dyn ...>`.
3. `ArtifactStoreCursorDisposer<S,M>`: 7 `ArtifactStoreOwnedDisposer` methods, `close_inner`, `new`, `Default`, `Drop` (about 11).
4. `ArtifactOperationWire<M>`: `canonical` (4 function pointers over M), `with_original_receiving`, `with_original_target`, `with_original_edit_message::<M>` (`birth`/`admit`, `NativeMessage<M>` vtable with about 6 methods), `with_batch_digest` (`admit_artifact_batch_digest::<M>`): about 17.
5. The shared preparation factory is a derive-generated concrete type in the mutations crate: only its vtable is referenced here, no codegen.
6. `EnergyNativeInitialSource`: concrete over S, small.

Release builds do not share generics across crates, so every one of items 1 to 4 is codegen'd here. A catalog crate that holds `EnergyModelCatalog` would only relocate the same instantiations (as the earlier audit said); erasing them in the framework would need a new owners constructor and re-priced quotes. The instantiations differ by type parameter, though: item 2 needs only S or only M, item 4 only M, item 3 both, and the quotes depend only on the factory types' layout. So the chosen option is leaf-owned specializations behind non-generic newtypes: each heavy generic is instantiated by a delegating method that lives in a small crate of its own, and the root keeps only constructors and quotes. The five leaf units (owned snapshot retirement, shared snapshot retirement, mutation retirement, operation wire, cursor) compile in parallel, each with a smaller closure and no cross-type instantiation; a fifth leaf, the owners authority, holds the `DocumentStoreOwners<S,M>` functions and compiles after them (see the 4 GiB section). No framework file changes, no semantic change; the erased-core option was rejected because it changes the retirement accounting contracts, and a catalog crate because it moves rather than splits the peak.

## Before and after instantiation counts (named instances counted by reading, not a rustc measurement)
| Group | Root before | Root after | New home |
|---|---|---|---|
| Owners generic functions (`shared_semantic_source_demands`, `admit_source_constructor_with_shared_semantic_preparation`, `from_sources`; `source_birth_bytes` only in tests) | 4 (+`with_batch_digest`) | 0 | owners authority (4 plus about 5 default `canonical` wire pointers) |
| Owned factory methods over S | 7 (+5 transitive) | 0 | initial authority (`🥚️init`) |
| Shared snapshot factory methods over S | 5 (+5 transitive) | 0 | snapshot authority (`📸️snap`) |
| Owned factory methods over M | 7 (+5 transitive) | 0 | mutation authority |
| Cursor disposer methods over S and M | 11 | 0 | cursor authority |
| Operation wire over M | about 17 | 0 | operation wire authority (about 12), owners authority (about 5) |
| Total S/M-typed | about 67 | 0 | 6 leaf units |
The root keeps only `EnergyNativeInitialSource` (concrete over S) and the `OriginalStoreGenesisOwner` consts; the type-independent blanket `FactoryRetirement` methods stay in the leaves that derive them.

## 4 GiB per unit
Rule: on a 16 GB worker every compilation unit (crate) must peak at 4,096 MiB or less in the release `wasm32-wasip2` build (lean recipe: LTO off, 16 codegen units).

Evidence found (no new measurement; no process ran):
- `🗑️generated/ceiling-test.log` (2026-11-29, unit-ceiling report over `.cache/b/r/m/components/build-telemetry/units.jsonl`), peak MB in `wasm32-wasip2`: initialization 10,737 (`release+lto-off`) and 7,537 (`release`); mutations 7,877 and 7,755; snapshot 8,893 and 4,210; hub-energy 3,986; hub-energy-component 8,515; energy-model-diff 2,012 (1,614 at cgu-16); energy-model-viewer 1,939 and 1,888. Other energy-model crates, including the editor and viewer initialization crates, are not in the exceeded list, so each stayed below the 1,536 MB library budget; no peak value was found for them.
- `energy-snapshot-peak.md`: snapshot 4,693 MiB, 262 s; initialization 8,205 MiB, 317.7 s wall, 305.0 s CPU, 704.1 MiB emitted.
- `wpF63d4-compiler-observations.jsonl`, `wBTHgRm-cargo-diagnostics.jsonl`, the live `units.jsonl` and `units-darwin-arm64.jsonl`, the build logs and the serial-memory log hold no row for any energy-model crate, so per-crate peaks for snapshot-state and the initialization neighbours are missing beyond the lines above.

Judgement: the 38-line root loads the same rlib metadata of S and M as the viewer crate, which has a far larger closure and peaks at 1.9 GiB; metadata loading, which every leaf pays again, is therefore at most about 1.2 to 1.9 GiB. Mutations at 7.8 GiB shows the 306-variant enum is expensive where it is derived, but the initialization crate derives nothing (the walks over M are the retirement and wire instances, counted as instances). So more than 6 GiB of the 8.2 GiB is instance codegen and its monomorphized drop glue, about 94 MiB per named instance over about 67 instances, and the carve divides exactly that.

Predicted peak per unit (baseline 1.2 GiB for S-only, 1.7 GiB for M-only, 1.9 GiB for both, plus 94 MiB per instance, 1.5 times for instances over both S and M):
| Unit | Instances | Predicted peak |
|---|---|---|
| initial authority (`🥚️init`) | about 12 over S | 2,300 MiB |
| snapshot authority (`📸️snap`) | about 10 over S | 2,100 MiB |
| mutation authority (`🧬️mut`) | about 12 over M | 2,900 MiB |
| operation wire authority (`🧵️wire`) | about 12 over M | 2,900 MiB |
| cursor authority (`🧹️disp`) | 11 over S and M | 3,400 MiB (PREDICTED PEAK UNIT; 4,000 if the 1.5 factor is 2) |
| owners authority (`🏛️own`) | about 9 over S and M | 3,200 MiB |
| root | none (state module, genesis consts) | 1,900 MiB |
The earlier design had one mutation authority with 7 retirement methods plus the operation wire (about 24 instances over M): 1.7 plus 2.3 is about 4,000 MiB or more, so it is split. The Owners functions and the `from_sources` default wire pointers mix S and M and instantiate generics through all five factory types; left in the root they would cost 1.9 plus 0.85 plus an unmeasured transitive closure, which can exceed 4,096 MiB, so they moved behind the owners leaf without a semantic change: `EnergyModelCatalog` delegates to `energy_source_demands()` and `admit_energy_sources(grant)`; `EnergyModelCatalog`, `EnergyModelGenesis`, `EnergyNativeInitialSource` and `EnergyModelStorePreparationFactory` keep their types and paths. Critical path prediction: leaves in parallel about 100 to 130 s (the cursor leaf is longest), owners leaf about 90 s, root about 30 s, so about 250 s against the 318 s baseline.
The former single snapshot authority (about 22 instances over S, 3,300 MiB and up to 4,000) is split into the owned-value newtype `EnergyInitialRetirement` (second factory of the owners, `ArtifactOwnedValueRetirementFactory<S>`) and the shared-snapshot newtype `EnergySnapshotRetirement` (first factory, `SnapshotRetirementFactory<S>`). The owners take F1 and F2 as separate type parameters, so the split changes no semantics; the layout test asserts both newtypes equal the framework factory size. Fallback if the cursor authority exceeds 4,096 MiB: none cheap; its seven methods share one `ArtifactStoreCursorDisposer<S,M>` closure.

## Keep rule
Keep only if every unit (root and all six leaves) peaks under 4,096 MiB and the summed critical path of root plus leaves is no worse than 318 s wall. Otherwise discard the stage.

## Files
Generator: `energy-model-carve-stage.py`. Stage `🗑️generated/e/tree` (relative to the repo root):
- Edited (checked out): `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🌱️initialization/🦀️.rs` (the Owners aliases, `source_copy` and the two producer bodies are replaced by delegation to the owners authority; test module added), its `📦️packages/🦀️rust/Cargo.toml` (owners authority dependency, three leaf dev-dependencies for the layout test, the unused operation-wire dependency removed), `…/🔋️model/Cargo.toml` (six workspace members and workspace dependencies), root `📋️build-owners.json` (six owner entries).
- New crates under `…/🌱️initialization/`: `📸️snap` (`semio-s-artifact-energy-model-initialization-snapshot-authority`, `EnergySnapshotRetirement`, shared snapshots only), `🧬️mut` (`…-mutation-authority`, `EnergyMutationRetirement`), `🧵️wire` (`…-operation-wire-authority`, `operation_wire()`), `🧹️disp` (`…-cursor-authority`, `EnergyCursorDisposer`), `🥚️init` (`…-initial-authority`, `EnergyInitialRetirement`), `🏛️own` (`…-owners-authority`, `Owners`, `energy_source_demands()`, `admit_energy_sources(grant)`), each `🦀️.rs` plus `📦️packages/🦀️rust/Cargo.toml`. The longest stage path is 252 characters.
- New test: `…/🌱️initialization/🧪️tests/🛂️authorities.rs`, registered as `authority_tests` in the root (the four newtype leaves are its dev-dependencies).
Public paths and type identity: `EnergyModelCatalog`, `EnergyModelGenesis`, `EnergyNativeInitialSource` and `EnergyModelStorePreparationFactory` are unchanged and need no re-export; the new types are crate-private aliases. Short directory names keep every stage path under 256 characters.
Not changed: snapshot-state and mutations crates, any framework file, `🔒️dependencies.json` (no external dependency added), fixtures (`🧪️tests/🔣️.json` unchanged), budgets: `repo limits` has one global policy (`…/🚧️limits/🔣️.json`) and no per-crate budget rows, so none is invented; the six new crates and the root need a fresh `repo limits` prediction (to be measured).

## Desk-check
- Types and traits: both retirement traits are implemented method for method (7 and 5, including the two with provided defaults, `retirement_cold_bytes` and `retirement_cold_release`), through UFCS so the shared name `retirement_birth_bytes` is unambiguous; the disposer implements all 7 methods including `close_phase_witness`; `FactoryRetirement` comes from the blanket impl over `FactoryPayloadRetirement`, derived on a unit struct exactly like the framework factory (same `CloseState`, zero size), so quotes and ticket births are identical. Layouts are asserted equal in the new test.
- Behaviour: the wire is built in the original order (`canonical`, receiving, target, edit message, then batch digest); `Owners::with_batch_digest` only sets that digest, so dropping it from the root is exact. `source_copy`, `size_of::<Disposer>` and every quote are unchanged by construction.
- Visibility: all used items are `pub` and reachable through `semio_os_kernel::os_store` (`ArtifactStoreCloseHost/View/CursorDisposer/OwnedDisposer`, `document_store_owners::BoundedArtifactRetirementFactory`) and `semio_framework_value` (all names located in its `pub use` lists); `owners.operation_wire` and `ArtifactOperationWire::canonical`/`with_batch_digest` are `pub`.
- Manifests: workspace key has 8 `..` and resolves to the model `Cargo.toml`; the operation-wire path (13 `..`) resolves lexically to the store crate; dependencies are declared in the workspace table; no features.
- Cycles: leaves depend only on kernel, value, snapshot, mutations (and operation-wire); the owners leaf depends on the five other leaves; the root depends on the owners leaf (and on four leaves in tests only); nothing depends back. The Energy mutations crate is not edited (another stage regroups it); the carve only needs `EnergyModelMutation` and `EnergyModelMutationPreparationFactory` to keep their paths.
- Consumers: editor and viewer initialization crates use the root crate's public items only; the earlier `#[path]` use of the state module is untouched.
- Open risks (cannot be excluded without a compile): trait-object lifetime defaults in the `Reply`/`Complete` aliases (they expand to the same paths as the trait, so should match); a small delegating function can still be cross-crate inlined, which would put its callee back in the root; the cursor authority (11 instances over S and M) is the predicted peak unit and may exceed 4,096 MiB; the owners leaf adds a serial step to the critical path; every figure is an estimate from one old telemetry sample. The keep rule decides.
- Relation to the member split: independent (different crates and files); no shared file, so either landing order works. Locks overlap with the TXT stage (model, energy bridge and hub `Cargo.lock`), so the TXT stage must run `stage lock` again after the Energy stage lands (Energy runs first).

## Queued sequence (runs FIRST after the Play release lands, before the TXT stage; none of it ran)
1. `python3 -I energy-model-carve-stage.py` (builds `🗑️generated/e`; needs `repo land checkout`, so only after the release; `--dry` already passes).
2. `repo stage lock <stage>` on the live tree (regenerates the three Cargo.locks: model, energy bridge, hub).
3. `repo stage typecheck <stage>`, then `repo stage test <stage>` (the two new tests, the existing store and initial-source tests, consumers).
4. Timed baseline on the live tree: `/usr/bin/time -l repo cargo --store=shared --configuration=release -- build -p semio-s-artifact-energy-model-initialization --target wasm32-wasip2` (lean recipe, LTO off, 16 codegen units); record peak MiB and wall.
5. `repo stage cargo <stage>` per unit, one compile at a time: each of the six leaves alone, then the root; record peak MiB and wall of each; also `repo limits` on the changed and new crate paths.
6. Apply the keep rule: every unit under 4,096 MiB and a summed critical path no worse than 318 s; otherwise discard the stage (fallback: split the cursor disposer).
7. `repo land <stage>`.
