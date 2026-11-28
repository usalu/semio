# Energy model mutations and initialization carve (2026-11-27)

Status: NOT carved. No source, manifest or admission change was made. The two temporary carving entries (`semio_s_artifact_energy_model_mutations`, `semio_s_artifact_energy_model_initialization`) stay in the admission schema.

## Findings

### No shard pattern exists to mirror
- BIM `mut-any-<n>` crates are one leaf payload per crate. Energy already has the same split: 60 `semio-s-artifact-energy-model-mut-*` leaf crates. The BIM aggregate (`ModelMutation`, about 460 variants) stays one enum in one crate. It is not on the carving list, because it does not use `retained`.
- The admission `families` entries (ifc2x3, ifc4, ifc4x3-add2) are generated catalog shards. They are not mutation aggregates.
- Neither crate is generated. The mutations crate is a 35 KB hand-written `🦀️.rs` plus small codecs. The initialization crate is 3.7 KB of source plus a 6 KB state file.

### Where the memory goes
- Not source size. Existing telemetry (`.cache/b/r/m/components/build-telemetry/units.jsonl`) shows 6.1 to 8.1 GB peaks for the mutations lib, with a 1.0 GB rlib output. The redeploy log notes the initialization rlib at 1.26 GB from 3.7 KB of source.
- Cause: one `EnergyModelMutation` enum with about 390 variants carries `#[derive(dsl::Mutations, ... retained)]`.
  - The derive (`🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🔁️mutations-expansion` and `🧳️retained`) emits about 25 match-heavy trait methods per variant. The retained dispatch alone adds about 17 methods and a state enum per variant.
  - Each match instantiates the leaf crates' generic `RetainedMutationLeaf<Snapshot, Aggregate>`, `MutationKind<Snapshot, Aggregate>` and `ColdMutationKind` impls for `Aggregate = EnergyModelMutation`.
  - All of that monomorphizes inside the aggregate crate.
- Energy is the only production aggregate using `retained`. This is why it, and not BIM, exceeds the budget.
- The initialization crate pays the same cost again. It instantiates `DocumentStoreOwners<EnergyModelSnapshot, EnergyModelMutation>`, `PagedOneItemPreparationFactory` and the retired-owner factories over that enum. Its source has nothing left to split along the taxonomy.

### Why a taxonomy carve is not possible with the current framework
- Rust orphan rules force every trait impl for `EnergyModelMutation`, and its generic instantiations, into the crate that defines the enum.
- The `Mutations` derive only accepts direct single-leaf payloads: one `MutationLeaf` descriptor per variant. It has no nested or family aggregate.
- `component_roots` in the derive only validates source scopes. It does not split code generation.
- Splitting would need a new framework capability, in one of two forms:
  1. Family enums (zone, surface, hvac, schedules, and so on), each with its own derive in its own crate. The top aggregate would forward to the families, and the derive would gain a nested-aggregate leaf kind. The flat wire tag `mutation` would have to be preserved, or every fixture, oracle, proto, graphql and json schema regenerated.
  2. A function-like derive that emits per-family dispatch free functions (diff, inverse, retained decide/inverse/close, and so on) over the concrete enum. These would be compiled in family crates sitting above a base crate that defines the enum with only local-trait glue.
- Either option changes `semio-os-command`, `semio-os-kernel` and the `dsl` derive, which a hundred-plus dependents share. It also changes the retained-clone custody contract. That is a framework design task, not a crate carve.

### Attempted verification
- No release wasm32-wasip2 measurement was run. The host was saturated (load average about 9, about 260 MB free pages plus other agents' rustc processes). A 7 GB rustc run would breach the shared-host rule. Existing telemetry stands as the baseline.

## Recommendation
1. Open a framework ticket: "Nested family aggregates for `#[derive(Mutations)]` (retained included)".
2. Split into one family crate per taxonomy group, for example zone/space/surface/fenestration, materials/constructions, internal gains, hvac, plant/electrical, schedules, simulation. The group sizes are roughly the 60 existing leaf crates divided into 8 to 10 groups of 35 to 45 variants.
3. Then carve initialization by family-sharding the retained owners it instantiates.
4. Keep the two carving entries (`split-families`) until then. Remove each after its measured peak is at most 1536 MB, as `resolved` verdicts require.

## Changed files
- This report only.
