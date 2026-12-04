# Energy Compile-Peak Carve 2026-12-04

## Baseline (previous release, wasm32-wasip2 lean recipe)

| Crate | Peak RSS | Wall |
|---|---|---|
| semio-s-artifact-energy-model-mutations | 7,715 MiB | 467 s |
| semio-s-artifact-energy-model-initialization | 8,205 MiB | 318 s |
| semio-s-artifact-energy-model-snapshot | 4,693 / 4,787 MiB | 262 / 275 s |

## Changed (snapshot state carve)

New crate `semio-s-artifact-energy-model-snapshot-state` owning the whole `🧳️state` subtree (rows, sparse patches, read views, retained field preparation). Source files stay in place; only the manifest is new, so relative fixture includes of the separate snapshot-tests crate are untouched.

- Added `📸️snapshot/🧳️state/📦️packages/🦀️rust/Cargo.toml`.
- `📸️snapshot/🧳️state/🦀️.rs`: root `extern crate` aliases for protocol, model, schedule, calendar, air_exchange.
- `📸️snapshot/🧳️state/🪡️fields/🔎️key/🦀️.rs`: `crate::state::X` became `crate::X`.
- `📸️snapshot/🦀️.rs`: `pub mod state` became `pub use semio_s_artifact_energy_model_snapshot_state as state;` (public paths and type identity preserved; the 32 external users of `snapshot::state` are unchanged).
- `📸️snapshot/📦️packages/🦀️rust/Cargo.toml`: dependency added.
- `model/Cargo.toml`: workspace member and workspace dependency added.
- Side effect: `repo limits` had flagged the snapshot crate over its source-byte ceiling (263,996 of 262,144 bytes, 32/32 files); the carve removes about 1,100 lines of that crate.

## Mutations aggregate: not carved (finding)

Coordinator suggested `#[mutations(group)]` families (repo limits: predicted 1889 MB vs 1536 MB ceiling, 306 variants). The grouped mechanism exists (norm en1999 aggregate), but `expand_grouped_mutations` refuses `retained` and `retire_cold`, which the Energy aggregate uses; the Energy native derives (`EnergyNativeTargets`, `EnergyNativeActions`, NativeReceive, retained dispatch) also generate against a flat enum, and the text/binary op codecs use the flat `DslEnum`. Fitting it needs a framework extension (grouped + retained dispatch + native action/target tables forwarding to groups) plus about 55 group enums in the existing `mut-*` crates, with 626 files referencing `EnergyModelMutation` (almost all via leaf `.into()`, only one explicit variant path). That is a multi-step change that must be proven with the framework derive tests and an exhaustive variant round-trip; not attempted here to avoid a half-done change under a running release.
Orphan rules rule out moving the aggregate's trait impls into another crate.

## Initialization: not changed

The catalog split proposed in energy-snapshot-peak.md would likely move the 8 GiB peak rather than cut it (generics over the 306-variant enum are instantiated wherever the catalog lives). Real reduction depends on the grouped mutation carve above.

## Measurements

State crate build: `repo cargo --store=shared --configuration=release -- build -p semio-s-artifact-energy-model-snapshot-state --target wasm32-wasip2` was still queued in the capacity broker after about 10 minutes (needs 1536 MB; host swapping; five requests ahead), so no compile, test or peak is recorded yet. Log: `🗑️generated/energy-state-build.log`.

## Grouped Energy mutations: plan (not started in the live tree)

Requested follow-up: extend `#[mutations(group)]` to support `retained` and `retire_cold`, then regroup the 306 variants into families of at most 231. This was not started in the live tree because the framework derive crates are shared by every product and the tree replicates live to all machines; a half-applied derive change would break unrelated builds. Required work, in order:

1. Schema and tests first (`🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🧪️tests/🧩️grouped-dispatch`): add cases where a grouped root carries `retained` and `retire_cold`, asserting the same expansion surface as the flat path (preparation factory, closing and terminal states, wrappers).
2. `🔁️mutations-expansion/🦀️.rs`: `expand_grouped_mutations` currently returns an error for `retained`/`retire_cold`. A grouped root needs a retained state enum with one boxed group preparation per group (about 55 arms instead of 306), and each group enum needs `RetainedMutationLeaf<Snapshot, M>` with its own preparation wrapping the leaf preparations (leaf instantiated with the group as M, converted to the root through `From<Group>`). Retained dispatch lives in `🧳️retained/🦀️.rs` and is per-variant today.
3. Energy native derives (`✨️derive/🎯️targets`, `🎯️action`) only accept flat single-leaf variants; they must forward to groups for a grouped root and be applied per group.
4. The flat `DslEnum` binding used by the text and binary op codecs (`🚪️io/📝️text/🧬️mutations`, `💾️binary/🧬️mutations`) and `🌉️native-cold` must be reworked per group.
5. Add about 55 group enums in the existing `mut-*` leaf crates (each already re-exports its leaves) and make the root `EnergyModelMutation` a grouped aggregate with `#[value(grouped, tag = "mutation")]` so the flat wire tags are preserved (precedent: norm en1999). Fixture-compare the tag set, descriptors and a round trip of all 306 kinds before and after.
6. Regenerate locks via repo tooling, run `repo limits` on every touched crate, then measure each crate once through the repo cargo ingress.

Expected effect: leaf generics are instantiated with a family-sized M inside the leaf-family crates (parallel, small) instead of with the 306-variant root in one crate.

## Update (locks and limits)

- Locks patched by hand (no re-resolution, so no version drift): added the `semio-s-artifact-energy-model-snapshot-state` package and the snapshot dependency edge in `🔋️model/Cargo.lock`, `🔋️energy/🏭️bridge/Cargo.lock`, `🗄️stdio/🗿️artifacts/📽️pptx/Cargo.lock` and `🌎️hub/Cargo.lock` (the four locks that contain the snapshot crate).
- `repo limits` on snapshot, state, energy bridge and pptx: 0 over (the earlier snapshot source-byte OVER and the missing-lock OVER are gone).
- State crate compile and snapshot-tests: still queued in the capacity broker at the time of writing; the queued invocation started before the lock edit, so if it fails on the lock, rerun it.
- Grouped derive extension and Energy regrouping: not started; needs a staged changeset (`repo land checkout` flow) and several multi-hour compile cycles on a saturated host. The plan above stands.
