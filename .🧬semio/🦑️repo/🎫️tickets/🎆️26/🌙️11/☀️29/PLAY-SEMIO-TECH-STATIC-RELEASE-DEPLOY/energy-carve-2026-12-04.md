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

## Grouped retained dispatch: design finding (no stage landed)

Design worked out for the staged derive extension, and the blocker that stops an unattended landing:

- A group enum already works as a standalone retained aggregate when it carries `group` plus `retained` (the flat retained expansion treats the group as aggregate with M = group), so leaf generics would be instantiated with the group type inside the family crate, which is the intended memory cut.
- The grouped root can then reuse the flat retained expansion with each variant's group type as its "leaf", if every group implements `RetainedMutationLeaf<P, Root>` with a preparation adapting `RetainedMutationPreparation<P, Group>` to `RetainedMutationLeafPreparation<P, Root, Group>` (`🔨️modules/📡️replication/🎮️mutation/🧳️retained/🦀️.rs`). Most ports map one to one; `take_inverse` needs `Vec<Group>` to `Vec<Root>` via `From<Group>`.
- Blocker: `close_demand`, `close_work_demand` and `close_reply` take `RetainedMutationCloseContext<'_, M>`, which borrows an `Arc<dyn ArtifactOwnedValueRetirementFactory<M>>` that retires inverse mutation rows of type M under the paid-retirement protocol. A group preparation needs a factory for the Group type while the root supplies one for Root, and a borrowed `&Arc<dyn ...>` cannot be converted without either (a) a new factory adapter owning custody of retired rows, or (b) changing the context to carry a retirement function independent of M. Either touches the original-retirement custody and cancellation invariants (`RetainedCloneClose`, `OriginalRetirementCloseLoan`), so it needs an owner design decision and the retained-protocol law tests, not a blind staged edit.
- Therefore nothing was staged or landed; the live framework is untouched. Remaining steps after that decision: (1) schema/fixture cases in `✨️derive/🧪️tests/🧩️grouped-dispatch`; (2) `retained`/`retire_cold` allowed in `expand_grouped_mutations` (retire_cold forwards per group); (3) group-side `RetainedMutationLeaf` impl emitted by `group` + `retained`; (4) Energy native derives and text/binary codecs per group; (5) about 55 group enums and the grouped `EnergyModelMutation`; (6) locks, `repo limits`, one measurement per crate.

## Factory adapter decision: analysis (blocked as specified)

Decision received: the group preparation owns an adapter around the root-typed retirement factory; close context unchanged; `From<Group> for Root`; fixture proving flat and grouped dispatch give identical inverse rows, receipts and wire bytes. Checked against `ArtifactOwnedValueRetirementFactory<T>` (`🧰️framework/🔨️modules/🌱️value/♻️retirement/🏭️factory/🦀️.rs:313`):

- The leaf preparations inside a group are instantiated with M = Group, so they need a `Factory<Group>` while the context supplies `&Arc<dyn Factory<Root>>`.
- Mutating methods (`retire_owned`, `recover_retire_owned`, `retirement_cold_release`) take `&mut Option<T>` / `T` and must leave the value resident when a turn is pending or refused. An adapter can honour this: take the group value, wrap it with `From<Group>`, call the root factory, and on a pending or refused turn move it back by matching the root variant (the root is the union of groups, so the reverse extraction exists).
- Quote methods are the blocker: `retirement_birth_bytes(&T)`, `retire_owned_work_demand(&T)`, `retire_owned_demands(&T)` take a borrowed `&Group` but the root factory needs `&Root`. A `&Root` cannot be built from `&Group` without cloning the payload, which is an allocation outside the paid-retirement accounting and so changes the retirement receipts the fixture is meant to keep identical.
- The alternative, a stateless per-group factory built by the group derive, breaks the exact-issuer identity check (`FactoryIssuerIdentity`: data pointer and `TypeId` of the borrowed issuer) that protects inverse custody across cancellation.

So the specified adapter cannot keep receipts byte-identical as it stands. Options that remain, all needing an owner call before any stage is landed: (1) add `&Root`-free quote entry points to the factory trait (for example quote by group projection, `fn retire_owned_demands_of<G>(&self,&G)` on root factories that know their groups), keeping the root issuer; (2) change the leaf close context to carry the root issuer plus a `Group -> Root` view so quotes go through a borrowed root view; (3) keep inverse rows in root type from the leaf (leaf `M` = root) and instead cut the aggregate's cost by moving only the non-retained derives (the ten value, DSL, canonical and native tables, about 70 percent of the 306-arm surface) into the grouped form while the retained preparation stays flat. Option 3 changes nothing in retirement and is the smallest step; it needs the Energy native target/action derives to forward to groups.
Nothing was staged or landed; the live tree is unchanged.

## Option 3 / option 1 follow-up: why it was not started (2026-12-04)

- Option 3 as worded cannot be built on a single enum: the root is either flat (variants are leaves) or grouped (variants are groups). Keeping the retained preparation flat means the root crate still instantiates the retained generic machinery for all 306 leaves with M = root, so the group derives would only move the cheap per-arm dispatch tables. Whether those tables are a material share of the 7,715 MiB is unmeasured; the retained preparation is the larger suspect (306 boxed leaf preparations plus per-variant demand, work, decide, inverse, close and terminal arms).
- First step that should come before any derive work: an attribution run of the mutations crate with `retained` temporarily removed (peak and wall of everything else). It cannot be done safely here: `repo cargo` compiles a snapshot of the live tree and `repo stage` only overlays test and typecheck runs, so that experiment would need a live-tree edit that every machine replicates within a second.
- Option 1 (group-aware quote entry points on the factory trait) is the sound long-term path, but it is a framework API change with the retained-protocol law tests as gate, and every step needs a compile of the Energy crates, which waited about 20 minutes in the capacity queue per attempt during this run.

## Option 1 investigation (2026-12-04): outcome

No stage was landed; the live tree is unchanged. Findings that fix the scope of the real work:

1. Group preparation adapter is straightforward in shape: `impl RetainedMutationLeaf<P, Root> for Group` whose preparation wraps `<Group as RetainedMutation<P>>::Preparation` (the flat retained expansion already makes a `group` enum a retained aggregate with M = Group), delegates every port (payload type is the same `Group`; diff type must equal `Root::Diff`), and converts `take_inverse` with `From<Group> for Root`. The concrete store-glue factory (`concrete_mutation_apply_preparation_factory!`) must be emitted only for the root, not per group.
2. Factories: the only generic stateless factory is `OwnedValueRetirementFactory<T>` (`🔨️modules/🌱️value/♻️retirement/🏭️factory/🦀️.rs:360`). Its quotes depend on `T`: `retirement_birth_bytes` is `size_of::<ControlledRetirement<T>>()`, so a group-typed factory quotes different bytes than the root-typed one for the same row. Receipts (paid-retirement quotes) therefore differ unless quotes are issued in root terms, which is exactly option 1: root factories need quote entry points over a group value (`retire_owned_demands_of(&Group)`, birth bytes and work demand likewise), generated by the `RetireOwned` derive for a grouped root, and the group adapter's `Factory<Group>` must forward quotes to them and wrap the value with `From<Group>` for the mutating `retire_owned` / `recover_retire_owned`, moving it back on a pending turn by matching the root variant.
3. Identity: `FactoryIssuerIdentity` is captured and checked only by the outer `RetainedMutationOwner`, so the adapter is free to build its `Factory<Group>` view per root issuer; it must be allocation free (a borrowed view stored in the preparation, not a new `Arc` per call), which needs a lifetime-carrying context variant or a pointer view proven by the existing identity law.
4. Remaining work after that: allow `retained` and `retire_cold` in `expand_grouped_mutations`; Energy native target/action derives and `DslEnum` text/binary codecs per group; about 55 group enums; fixtures proving identical inverse rows, receipts and wire bytes (flat vs grouped, including a cancelled sequence) in `🔨️modules/📡️replication/🎮️mutation/🧳️retained/🧪️tests`; then a real compile of the Energy crates.
5. Tooling gap for the follow-up: `repo stage` overlays test and typecheck runs only, and `repo cargo` compiles a snapshot of the live tree, so no tool compiles a staged Rust crate; and a full Energy compile queued about 20 minutes in the capacity broker. A staged-crate compile entry (`repo stage cargo`) would remove the need to land before compiling.

## State crate build result

`repo cargo --store=shared --configuration=release -- build -p semio-s-artifact-energy-model-snapshot-state --target wasm32-wasip2` ended after 4,004 s with exit 137: the host memory warden killed the repo driver process (bun, 648 MB, compressed memory over its danger line). No rustc error was reported before the kill and the state crate itself was not reached (dependencies were still compiling on a cold store), so there is no compile verdict, no test run and no peak for it. The 864 MiB "maximum resident set size" in the log is the driver's, not a compiler peak. The four hand-patched lock files (model, bridge, pptx, hub) were verified intact on the live tree afterwards; the command's own lock rewrite was dropped by the tool because the live file had changed. Rerun on a quiet host: the same command, then `repo test-file` on the snapshot-tests crate sources.
