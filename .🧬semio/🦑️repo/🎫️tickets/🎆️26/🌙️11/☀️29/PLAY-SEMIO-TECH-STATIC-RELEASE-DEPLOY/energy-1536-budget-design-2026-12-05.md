# Energy Model Compile Budget Design, 2026-12-05

Status: DESIGN ONLY. Written by reading files and running no `repo`, cargo, rustc, bun, go or tsc command. No live source was edited and nothing was staged. Every peak below that is not quoted from a log is an estimate with its arithmetic shown, and the measurement plan (section 6) decides which estimate survives. Inputs: `energy-model-carve-2026-12-04.md` (the six-leaf stage), `energy-carve-2026-12-04.md` (the other agent's grouped-mutation analysis), `energy-snapshot-peak.md`, `🗑️generated/ceiling-test.log`.

## 0. Decisions in force and the policy, confirmed

Coordinator decisions applied:
1. HARD requirement: every compile unit at most 4,096 MB. 1,536 MB per library unit is a reported goal. A unit between the two is a `carving` entry with its measured peak.
2. Long-term fix: shrink the type surface by domain, so no crate instantiates the whole 306-variant `EnergyModelMutation`. The erased core is a secondary, compared option (section 3), not the recommendation.
3. The six-leaf initialization carve stays if its measured peaks are at or below 4 GB. The measurement plan decides that first.

Policy, read from `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json` (definition `Policy.unitCeiling`):
- Class `16g`: `hostMegabytes` 16384, `osReserveMegabytes` 6144, `libraryMegabytes` 1536, `finalMegabytes` 4096, `graphPlanMegabytes` 2048, `finalBackend` serial. The class fits as 6144 + 4096 + 2048 + 2 x 1536 = 15360 of 16384 MB. Confirmed: 1,536 MB per library unit, 4,096 MB per final link.
- `carving` is the closed list of units known to exceed their budget (124 entries today, 25 of them measured above 4,096). Entry format, verbatim from the existing entries (exactly these five keys, no others):
  `{ "crate": "semio_s_artifact_energy_model_mutations", "target": "wasm32-wasip2", "measuredMegabytes": 7089, "budgetMegabytes": 7798, "action": "split-families" }`.
  Rules (schema text and `🧪️tests/🧢️unit-ceiling/🟦️.ts` lines 30 to 45): the pair crate and target is unique; `budgetMegabytes` is at least the measured peak and at most `ceil(measured x 1.1)`; the peak must be measured at one compiler thread (the bound runner); a listed entry that fits its budget again is reported `resolved` and must be removed ("the list may only shrink"); an unlisted unit over the budget fails the build once `enforcement` flips from `report` to `fail`. The flip criterion is that no entry measures above `finalMegabytes` (4,096): today 25 entries do, so the hard 4,096 requirement is the same number the schema already uses as its exit criterion.
  Actions in use: `split-families` (62), `split-app-fleet` (25), `split-tests` (16), `split-store` (10), `serial-backend` (6), `thin-lto-closure` (4), `split-component` (1). All Energy entries use `split-families`; so do the new ones below.
- The three Energy entries today: snapshot 4,464 / 4,910, mutations 7,089 / 7,798, initialization 5,600 / 6,160 (all `split-families`). Entries for new crates are added only with a measured peak, at the same time the parent entry is removed or reduced.

### Evidence quality (the numbers disagree; this matters for every estimate)
| Crate | carving entry | `ceiling-test.log` (29 Nov) release+lto-off | log, release | earlier lean run (4 Dec) |
|---|---|---|---|---|
| initialization | 5,600 | 10,737 | 7,537 | 8,205 MiB, 318 s |
| mutations | 7,089 | 7,877 | 7,755 | 7,715 MiB, 467 s |
| snapshot (before the state carve) | 4,464 | 8,893 | 4,210 | 4,693 MiB, 262 s |
| diff | none | none | 2,012 | none |
| viewer | none | 1,939 | 1,888 | none |
Correction to the task statement: the 8,893 MB is the whole `snapshot` crate before the `snapshot-state` carve, in the lto-off profile (4,210 in `release`). The `snapshot-state` crate has never been measured: its only build was killed by the host warden after 4,004 s with no verdict (`energy-carve-2026-12-04.md`, "State crate build result"). Spread between profiles is up to 2x for the same crate, so every peak below is given as a low, mid and high value.

## 1. The floor: what any crate pays that depends on the snapshot and mutations types

Floor means cost that does not depend on how many generic items a crate instantiates: process baseline, metadata decode of the dependency closure, trait-solver and type-checking work on the types it names, and the unavoidable monomorphization of the item layouts. Components:

1. Dependency metadata. Both types sit on the `semio_os_kernel` / `semio_framework_value` / pack-json closure. Hard evidence that this closure alone sits at the budget: units in the ledger that are small member crates, with one derive-heavy aggregate and no Energy types, peak at 1,544 to 1,607 MB (`semio_s_artifact_stdio_semio_mesh_member` 1,544; `semio_s_artifact_gis_gismap_config` 1,600; `semio_s_artifact_stdio_semio_cad_member` 1,607; the norm viewers and editors 1,582 to 1,870, "one `VcsArtifactApp` instantiation per crate", schema line 1056). So the framework floor F_fw is roughly 1.0 to 1.5 GiB for any crate that pulls the kernel closure and instantiates a small amount of it; the 1,536 goal is at the edge for the whole fleet, which is why it is a goal and 4,096 the law.
2. Snapshot types (S). `EnergyModelSnapshot` plus the state records: 48 record types (`StateSite` to `StateScheduleSet`, counted from the `records!` macro in `🧬️schema/📸️snapshot/🧳️state/🦀️.rs`), each carrying seven derives (`Debug, PartialEq, ToValue, NativeReceive, RetireOwned, SnapshotProjection, CanonicalJsonTree`), plus the diff patch types. Naming S only costs rmeta decode of the items used, but any generic over S needs the full set of impls resolved (the derive impls are trait objects of the same cursors). Estimated floor with S only: F_S about 1.2 GiB (viewer 1.9 GiB includes S, the diff, one app instantiation).
3. Mutation types (M). `EnergyModelMutation` is one enum of 306 variants (counted: 60 leaf crates, 306 variants, two to seven per leaf) with ten derives (`Clone, Debug, PartialEq, ToValue, FromValue, DslEnum, Mutations, NativeReceive, RetireOwned, CanonicalJsonTree`; `#[mutations(... retained)]`). The impl set of M has 306-arm matches for value, DSL, retained dispatch, native action/target tables and the retirement cursor. A crate that names M and instantiates a generic over it decodes all of those impls: estimated F_M about 1.7 GiB.
4. Both: F_SM about 1.9 GiB (the earlier carve's figures, the viewer as the upper bound: it is the only unit in the ledger that names S and a big closure, 1.9 GiB with an app instantiation inside, so the metadata floor is at most 1.9 and probably 1.5 to 1.9).

Where the per-instance cost comes from, counted by reading the framework (items instantiated per concrete type T, S or M):
- `ControlledRetirement<T>` (`🔨️modules/🌱️value/♻️retirement/🎮️controlled/🦀️.rs`): the frame is `{ value: ManuallyDrop<Option<T>>, core: ControlledCore }`. `ControlledCore` is already non-generic; the generic part is lines 79 to 130 (38 `fn`) and 311 to 474 (73 `fn`): `ErasedSnapshotRetirement`, `ErasedControlledRetirement`, `RetireOwned for ControlledRetirement<T>`, `RetirementCursor`, `Drop`, `new`, `take_original`, `original_slot_mut`. About 30 distinct functions plus 3 vtables and the drop glue of `Option<T>` and of T's `RetirementCursor` per T.
- `OwnedValueRetirementFactory<T>` and `SharedValueRetirementFactory<T>` (`🔨️modules/🌱️value/♻️retirement/🏭️factory/🦀️.rs` lines 313 to 406): 7 and 5 trait methods per T, each calling the above plus `controlled_retirement_birth_demand::<T>`, `shared_retirement_birth_bytes::<T>`, `admit_owned_retirement::<T>`, `admit_shared_retirement_into::<T>` (arc-custody, 27 `fn` in `🔗️arc-custody/🏭️factory`). `BoundedArtifactRetirementFactory<T>` (`🏪️store/🏗️initialization/🏠️owners/🦀️.rs` 737 to 760) re-implements the same 7 + 5 methods as thin calls into the above, so each T instantiates both paths.
- `controlled_retirement_birth_bytes::<T>` (`controlled/🦀️.rs` line 60): `const fn`, `size_of::<ControlledRetirement<T>>()`. A layout constant: it costs no codegen by itself, but it is the exact quote that must survive any redesign.
- `DocumentStoreOwners<P, Mutation>` (`owners/🦀️.rs`, 871 lines): 60 `fn` inside the `impl<P, M>` region (lines 133 to 735), of which the initialization crate reaches about 9 directly (`shared_semantic_source_demands`, `admit_source_constructor_with_shared_semantic_preparation`, `from_sources`, `with_batch_digest`, ...) and the rest through the `Drop` impl (line 596), `retire_envelope`, `retire_decoded_edit`, `UninstalledDocumentEnvelopeRetirement<P, M>` and the `ErasedSnapshotRetirement` vtable (line 609). Every `Arc<dyn ...<P>>` field means a vtable for each of the five factory types.
- `ArtifactOperationWire<M>` (`🏪️store/🎮️one-item/📬️publication/📥️lifted/🧵️operation-wire/🦀️.rs`, 146 lines): already a `Copy` struct of eight function pointers, but each pointer is a generic `fn` over M: `canonical_tree_source::<M>`, `semantic_schema::<P, M>`, `original_history_digest::<M>`, `admit_artifact_batch_digest::<M>`, `OriginalJsonReceiving::<M>` (the NativeReceive decoder over all 306 variants), the `NativeMessage<M>` vtable. About 17 instances, all walking 306 arms.
- `ArtifactStoreCursorDisposer<S, M>` (`🏪️store/🦀️.rs` line 542, defined in `semio_os_store_engine_owners::lifted_store`): 7 `ArtifactStoreOwnedDisposer` methods plus `close_inner`, `new`, `Default`, `Drop`: 11 instances over S and M together.
Total about 67 named S/M-typed instances in the initialization crate (consistent with the earlier carve's count), which at 306-arm width each is why a 38-line root costs 5.6 to 10.7 GiB.

Release builds do not share generics between crates when `-C opt-level` is 2 or 3 (rustc's `share_generics` default is on only for opt-level 0, 1, s and z). I could not read the effective opt-level of the lean wasi recipe without running a build (it is injected by the repo tooling, not in the model workspace manifest). If the recipe is opt-level 2 or 3, every downstream crate re-codegens drop glue and every generic from upstream; measurement step 1 checks the flags (section 6). If `-Zshare-generics` can be enabled for the unit, a large part of the per-instance cost disappears for free; this is the cheapest possible lever and is not assumed below.

Floor conclusion (estimate): F_S 1.2 GiB, F_M 1.7 GiB, F_SM 1.9 GiB at most (1.5 at best). So a crate that names the whole S and M cannot be assured under 1,536 MB by any amount of leaf splitting; with the domain partition below a crate names only one domain's S_d and M_d (about one eighth of the types) and its floor falls toward the framework floor F_fw, about 1.0 to 1.5 GiB. This is the structural argument for the domain partition: it is the only cut that reduces the floor, not just the instance count.

Per-instance cost, calibrated from the only unit with a known instance count: initialization (about 67 instances over F_SM 1,946 MiB): k = (5,600 - 1,946) / 67 = 55 MiB (carving entry), (8,205 - 1,946) / 67 = 93 MiB (lean run), (10,737 - 1,946) / 67 = 131 MiB (lto-off). Use k = 55 / 93 / 131 MiB as low, mid and high.

## 2. Recommendation: domain sub-models (long term), six-leaf carve (now)

### 2.1 The domains

The 306 variants sort into eight domains by their 60 leaf crates. Counted from the enum (variants per leaf in parentheses elsewhere in the source; sums computed by script):

| Domain | Leaf mutation crates | Variants |
|---|---|---|
| project | model, model_simulation, site, site_ground, run, sizing | 27 |
| geometry | zone, space, space_list, surface, surface_properties, boundary, enclosure, shading, shading_device | 44 |
| fabric | construction, material, finish, window_layer, window_layer_optics, window_layer_optics_visible, glazing, fenestration, fenestration_geometry | 46 |
| airflow | infiltration, leakage, ventilation, outdoor_air, room_air, air_loop, air_loop_nodes | 37 |
| gains | people_gain, people_gain_fractions, lighting_gain, lighting_gain_emission, equipment_gain, daylight_zone | 30 |
| schedules | day_schedule, week_schedule, year_schedule, year_schedule_holidays, fixed_schedule, time_series | 24 |
| hvac | thermostat, humidistat, setpoint, zone_equipment, ideal_loads, ideal_loads_limits, refrigeration, fault | 46 |
| plant_power | plant_loop, plant_loop_design, water_system, shw_system, solar_thermal, pv_system, pv_system_performance, battery, load_center | 52 |
Sum 306, 60 leaves, largest domain 52 variants. The same eight names partition the 48 snapshot state records:
- project (4): StateSite, StateGroundTemperatureConfig, StateOutputVariableSpec, StateSizingObject.
- geometry (7): StateZone, StateSpace, StateSurface, StateShadingSurface, StateSpaceList, StateThermalEnclosure, StateAdjacencyPair.
- fabric (5): StateMaterial, StateGlazingMaterial, StateGasMaterial, StateConstruction, StateFenestration.
- airflow (6): StateInfiltration, StateMechanicalVentilation, StateOutdoorAirSystem, StateAirflowNetworkDefinition, StateRoomAirModelAssignment, StateModelAirLoop.
- gains (4): StatePeopleGain, StateLightingGain, StateEquipmentGain, StateDaylightZoneConfig.
- schedules (8): StateScheduleLimits, StateConstantSchedule, StateDailySchedule, StateWeeklySchedule, StateCompactScheduleRule, StateAnnualSchedule, StateTimeSeriesSchedule, StateScheduleSet.
- hvac (7): StateThermostat, StateIdealLoadsSystem, StateHumidistat, StateSetpointManager, StateZoneEquipmentAssignment, StateRefrigerationConfig, StateFaultDefinition.
- plant_power (7): StatePlantLoopConfig, StateElectricalLoadCenter, StatePvSystemAssignment, StateBatteryAssignment, StateShwSystemConfig, StateSolarThermalConfig, StateWaterSystemConfig.
4+7+5+6+4+8+7+7 = 48, matching the record count. One taxonomy for state, diff and mutations: a mutation domain crate and its state domain crate share a name, so the domain-driven tree stays one concept (`📸️snapshot/🧳️state/<domain>` and `🧬️mutations/<domain>-group`). The schedules domain is a leaf of the dependency graph (other domains reference only `ScheduleId`, which already lives in the `schedule` engine crate), so it can be cut first.

### 2.2 Snapshot-state alignment

What drives `snapshot-state` (1,690 lines, 139 KB in 13 files; the `records!` macro in the root file expands seven derives per record, 48 records = 336 derive impl sets; plus `🔺️diff` 340 lines generating one patch type per record, plus `🪡️fields` 146 + 136 + 136 lines of branch and key machinery, plus the `🧬️schema` `EnergyModelState` with about 50 list fields): it is a pure derive-volume crate. Each `RetireOwned` derive emits a retirement cursor state machine, each `NativeReceive` a decoder, each `CanonicalJsonTree` and `SnapshotProjection` a projection, all concrete and non-generic. So there is no generic instantiation floor to remove here: cost is roughly linear in records, and splitting by domain divides it.

Cut: one crate per domain (eight), each owning its records and, beside them, their diff patch types and read views (the "code that repeats stays close" rule; the macro `records!` moves with them or is lifted into a tiny shared macro crate that is pure `macro_rules!`, zero codegen). `EnergyModelState` (the composition of 48 list fields) and the diff composition stay in a thin root `snapshot-state` crate that depends on the eight domain crates and re-exports every record under the current `state::StateX` path so the 32 external users do not change (the earlier carve already used `pub use ... as state`). Public paths and type identity are preserved; greenfield rules mean no compatibility layer is needed, only the re-export. Required audit: cross-domain field types (records reference `EntityId`, `ScheduleId` and engine crates, not each other: confirm no domain-to-domain edge other than into schedules), the `fields/branch` and `fields/key` machinery (its 136-line files enumerate fields of all records: it needs a per-domain split or a registration table), and orphan-rule placement of every `impl` (derives live with the types: fine).

Predicted domain crates, with F_S' = 1.0 GiB (S-only metadata, no M) and per-record cost r. Calibration: assume the state crate holds about 85 percent of the pre-carve snapshot release peak: 3,600 to 4,000 MiB (the carving entry says snapshot 4,464 for everything including state); r = (3,600 - 1,024) / 48 = 54, (4,000 - 1,024) / 48 = 62, and a pessimistic r = 72 from (4,464 - 1,024) / 48. Peak(domain) = 1,024 + r x n:
| Domain | n | r = 54 | r = 62 | r = 72 |
|---|---|---|---|---|
| project | 4 | 1,240 | 1,272 | 1,312 |
| geometry | 7 | 1,402 | 1,458 | 1,528 |
| fabric | 5 | 1,294 | 1,334 | 1,384 |
| airflow | 6 | 1,348 | 1,396 | 1,456 |
| gains | 4 | 1,240 | 1,272 | 1,312 |
| schedules | 8 | 1,456 | 1,520 | 1,600 |
| hvac | 7 | 1,402 | 1,458 | 1,528 |
| plant_power | 7 | 1,402 | 1,458 | 1,528 |
| root (composition, diff, 8 deps) | n/a | 1,300 | 1,400 | 1,600 (est. 1,024 + 300 to 580 for composing 48 lists) |
So all nine are at or near 1,536; schedules (8 records) is the only one likely over at the pessimistic r, and it can be split again (limits and constants vs the four schedule shapes). All far below 4,096. If the snapshot-state crate measures above 4,096 (unknown), this split is mandatory first; if it measures at 3,000 or less it is still worth doing for the 1.5 goal.

### 2.3 Mutations alignment (notes for the other agent; the crate is theirs)

The existing analysis (`energy-carve-2026-12-04.md`) already established: the grouped derive refuses `retained` and `retire_cold`; a group root needs the retained preparation per group; and the blocker is the quote asymmetry (`retirement_birth_bytes(&Group)` vs `&Root`; `FactoryIssuerIdentity` forbids a stateless per-group factory). Their option 1 (quote entry points over a group value) is the sound path; I could not find a staged tree for the grouped Energy mutations on disk (the `🗑️generated/energy-carve` directory of this ticket is empty, no other ticket holds an Energy grouping file), so this section is based on their written analysis only and does not read, edit or assume any stage.

What the mutations crate needs, so they can be told:
- Align the group level to the eight domains above (24 to 52 variants), with one domain crate per group; their earlier "about 55 group enums" is one per leaf crate and would leave the root with 55 arms instead of 8: also viable as a second level inside a domain crate, the domain level is what bounds a crate's surface. Alternative: group per leaf (55 to 60) aggregated by eight domain roots.
- Peak model (carving 7,089; lean 7,715 MiB; per-variant cost v): the mutations crate pays F_M-leaf + v x variants. Calibration: (7,089 - 1,741) / 306 = 17.5; (7,877 - 1,741) / 306 = 20.0 MiB per variant. A domain crate with n variants and F = 1,100 (loads only its leaf crates, not 60; unmeasured guess): n = 52 gives 2,010 to 2,140; n = 46 gives 1,905 to 2,020; n = 24 gives 1,520 to 1,580. So eight domains reach 4,096 with a wide margin (largest about 2.1 GiB), but to reach 1,536 each group would have to be at most (1,536 - 1,100) / 20 = 21 variants: at least 15 groups.
- The root over the groups must not instantiate the retained preparation over 306 leaves. That is the part of the surface that was never attributed (their finding: "attribution run with `retained` removed" still outstanding). The root keeps the flat 306 wire tags (precedent norm en1999 `#[value(grouped, tag = "mutation")]`): a 306-entry tag table is data, cheap.
- The retained blocker (quote asymmetry) is unlocked either by their option 1, or by the vtable quote constants of the erased core (section 3). That is the one place where the erased core and the domain split interlock.
- Text and binary op codecs use the flat `DslEnum` binding; they need per-group forwarding (their step 4).
- The same dependents then name only M_d plus the root enum's group tags (see 2.4).

### 2.4 The initialization crate under the domain partition

With groups, `EnergyModelMutation` becomes a root of eight groups and `EnergyModelSnapshot` composes eight domain states, but the initialization crate still instantiates the framework generics over the ROOT types. Drop glue and retirement cursor of root M call into the group cursors; with share-generics off those group instances are codegen'd again in the initialization crate. So the domain partition alone does NOT reduce initialization's instance count; it reduces what each domain crate pays and shrinks the floor only for crates that name one domain. Hence for initialization the answer is the existing six-leaf carve (section 4), and, only if measurement requires it, the erased core (section 3), which moves the instantiation into the domain crates where each is eight times cheaper.

## 3. The erased non-generic core (secondary option, compared)

### 3.1 Design

Compile the retirement frontier once, in the framework, over a small per-type vtable; each concrete type contributes only a vtable function in its own crate.

```text
struct RetireVtable {
  size: usize, align: usize,                    // layout of Option<T>
  frame_bytes: usize,                           // size_of::<ControlledRetirement<T>>()  (the quote)
  shared_bytes: usize,                          // shared_retirement_birth_bytes::<T>()
  supported: fn() -> bool, ready: unsafe fn(*const ()) -> bool,
  seed: unsafe fn(*mut ()) -> Box<dyn RetirementCursor>,
  drop_value: unsafe fn(*mut ()), clone: unsafe fn(*const (), *mut ()),
  cold_bytes: unsafe fn(*const ()) -> Option<usize>, cold_release: unsafe fn(*mut ()) -> Result<usize, ()>,
  encode/decode: per-wire entry points (see operation wire below),
}
```
Rules that keep the quotes exact: (1) the frame type stays `ControlledRetirement<T>` (a layout-only generic struct: `ManuallyDrop<Option<T>>` plus the existing non-generic `ControlledCore`), so `frame_bytes = size_of::<ControlledRetirement<T>>()` is computed in T's crate by the same expression as today and is byte-for-byte equal; (2) factories stay zero-sized: they obtain the vtable through a `RetireOwned` associated function (`fn erased_vtable() -> &'static RetireVtable`, emitted by the `RetireOwned` derive), not through a stored pointer, because a pointer field would grow every factory Arc allocation and change `document_store_owners_constructor_birth_bytes` and the bounded owner births (`bounded_artifact_store_owners_birth_bytes`); (3) an associated function of a concrete impl is compiled once in T's crate, whereas an associated `const` would be evaluated, and its function pointers instantiated, in the using crate: so `fn`, not `const`.

### 3.2 Framework files that change

All under `🧰️framework/`:
1. `🔨️modules/🌱️value/♻️retirement/🎮️controlled/🦀️.rs` (474 lines): `ControlledRetirement<T>` methods (lines 79 to 130, 311 to 474) become thin shells over new non-generic functions that take `(&mut ControlledCore, *mut (), &'static RetireVtable)`; `admit_frame`, `admit_typed_controlled_retirement`, `admit_empty_controlled_retirement` and `controlled_retirement_birth_demand` get erased cores; `controlled_retirement_birth_bytes::<T>()` stays a `const fn` (identical expression).
2. `🔨️modules/🌱️value/♻️retirement/🏭️factory/🦀️.rs` (406 lines): `OwnedValueRetirementFactory<T>` and `SharedValueRetirementFactory<T>` method bodies call the erased cores; the traits `ArtifactOwnedValueRetirementFactory<T>` and `SnapshotRetirementFactory<P>` stay typed (they are the public contract and the vtable-objects consumers hold).
3. `🔨️modules/🌱️value/♻️retirement/🔗️arc-custody/🏭️factory/🦀️.rs` and `🧬️contract` (the shared path): the same treatment for the 27 shared-custody functions.
4. `🔨️modules/🌱️value/♻️retirement/🦀️.rs` (1,009 lines, `RetireOwned` trait at line 48): add the required item `erased_vtable`; `🔨️modules/🌱️value/✨️derive` (the `RetireOwned` and `FactoryPayloadRetirement` derives) emit it; every hand-written `RetireOwned` impl must add it (hand impls are the main hidden cost; the `🧬️schema` lane has to be searched for them before landing).
5. `🛍️products/💻️os/🔨️modules/🏪️store/🏗️initialization/🏠️owners/🦀️.rs` (871 lines): `DocumentStoreOwners<P, M>` loses its 60 generic `fn` bodies to a non-generic `DocumentStoreOwnersCore` plus typed accessors; `BoundedArtifactRetirementFactory<T>` (lines 737 to 760) becomes shells; `bounded_artifact_store_owners_birth_bytes` unchanged.
6. `🏪️store/🎮️one-item/📬️publication/📥️lifted/🧵️operation-wire/🦀️.rs` (146 lines) and its `🧳️receiving/🦀️.rs`: the eight function pointers of `ArtifactOperationWire<M>` stay (it is already a vtable), but `canonical_tree_source::<M>`, `original_history_digest::<M>`, `admit_artifact_batch_digest::<M>` and `OriginalJsonReceiving::<M>` take their per-type behavior from the `M` crate's vtable (encode, decode, digest) and the framework supplies the erased driver once. The constructors `canonical()`, `semantic()`, `with_original_*` remain; their M-typed bodies move into M's crate.
7. `🏪️store/🦀️.rs` and `semio_os_store_engine_owners::lifted_store` (`ArtifactStoreCursorDisposer<S, M>`): disposer with a vtable for each of S and M.
8. Consumers that name these types: `🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🌿️vcs/🦀️.rs`, `🔌️plugin/📝️draft/🚫️none/♻️retirement`, `🔌️plugin/👥️presence/♻️retirement`, `🔌️plugin/🕹️interaction/♻️retirement`, `🛢️db/🗿️artifact`, many store tests and `🔨️modules/🛠️tool-machine/🔗️read/📤️transfer/🦀️.rs`, `🎒️pack/🔤️json/📥️decode/🧳️receiving`, `📡️replication/🎮️mutation/♻️retirement`, `…/🧳️retained`. About 35 non-test files plus test crates; greenfield: no compatibility layer, all fixed in one stage.

Per concrete type, in its own crate (snapshot-state domain crates, mutations domain crates): the derive-emitted `erased_vtable()` (about 12 monomorphic functions: drop, clone, size, seed, supported, ready, cold bytes, cold release, encode, decode, digest, targets).

### 3.3 Accounting contracts and quotes that change

- Unchanged by construction: `retirement_birth_bytes` (`size_of::<ControlledRetirement<T>>()` as `frame_bytes`), `shared_retirement_birth_bytes::<T>` (as `shared_bytes`), `document_store_owners_constructor_birth_bytes` (factories stay ZST), `ArtifactOperationWire` layout, issuer identity (`FactoryIssuerIdentity` is data pointer plus `TypeId`; the typed factory struct and its `TypeId` are unchanged).
- Changed: (a) the `RetireOwned` trait gains a required item, a public contract change for every implementor (derive-covered, hand impls manual); (b) `retire_owned` and friends now do an indirect call per step instead of a statically dispatched one: the paid-retirement WORK quotes (`retire_owned_work_demand`) stay equal, but the real elapsed cost per step changes slightly: run the retained-protocol law tests and the allocation-observing tests (`observe_retirement_allocations`) to prove identical allocation counts and receipts; (c) the unsafe boundary: `*mut Option<T>` access in erased form needs Miri or the framework's own testing allocator; (d) cancellation custody (`RetainedCloneClose`, `OriginalRetirementCloseLoan`) must still see the original on a pending or refused turn: the erased core writes back through the same `&mut Option<T>` pointer, so semantics hold if the unsafe wrapper is correct, and this is precisely the law test.
- Weighed against the hard 4,096 and 1,536 budgets: the earlier rejection ("changes the accounting contracts") was right that it touches the paid-retirement protocol, but the layout-derived quote constants survive intact (they are exactly what the vtable carries), so the contract change is the trait item, the indirection and the unsafe wrapper, not the numbers. Cost: about 35 non-test files, a derive change, hand-impl audit, law tests; one multi-step stage.
- Synergy with the grouped mutations: the quote asymmetry that blocks `retained` grouping (a group factory cannot quote in root terms from `&Group`) disappears when quotes are vtable constants and the Group's vtable is built with the ROOT's layout constants. Treat that as an independent reason to land the quote half of the erasure (just `frame_bytes` and `shared_bytes` in the vtable, no unsafe erasure of the frame) before the mutation grouping, in place of the "option 1 quote entry points".

### 3.4 Predicted effect (initialization crate after erasure)
Instances remaining in the root: the typed shells (7 + 5 + 7 trait methods, a few lines each, 15 instances at about 6 to 12 MiB each, since the callee is not instantiated) plus `EnergyNativeInitialSource` (concrete over S, small) and the owners constructor: about 20 shells x 9 = 180 MiB. Peak = F_SM + 180 = 1,946 + 180 = 2,126 MiB (range 1,700 to 2,300 with F_SM 1.5 to 1.9 GiB). Still above 1,536, below 4,096: no leaves needed. The 8.2 GiB does not disappear, it relocates: the mutations domain crates gain 12 vtable fns per domain (about 12 x 9 = 108 MiB each, as the vtable fns instantiate the same drop glue and cursors that the derives already require) and the snapshot-state domain crates gain the same.

## 4. The chain to the budget, per crate

| Crate | Cut | Needs | Reaches |
|---|---|---|---|
| framework erased core (3.2) | optional, secondary | 8 file groups, derive item, law tests | enables 1.5 to 2.3 GiB initialization with no leaves |
| initialization | land the six-leaf stage now; with the erased core it needs NO leaves (root only, about 2.1 GiB) | none beyond the stage | 4,096 at worst (section 5); 1,536 only with erasure plus domain partition (floor F_SM) |
| snapshot-state | eight domain crates plus a thin root, section 2.2 | audit of cross-domain edges, `fields/branch/key` split | about 1.2 to 1.6 GiB each |
| snapshot (the rest, `reference`, `original`, `structure`, 139-line root) | unmeasured after the state carve; most of its 4.2 to 4.5 GiB leaves with the state | measurement; if it keeps above 1.5, split `original` and `reference` | to be measured |
| mutations | eight domain groups, section 2.3 | grouped-retained support; quote asymmetry; text/binary per group | 2.0 to 2.1 GiB per domain, 1.5 needs at least 15 groups |
| diff | 2,012 (1,614 at cgu 16, per the log) | split by domain with the state | about 1.6 GiB after the domain split |
The initialization crate cannot reach 1,536 by leaves alone: every leaf still pays F_S, F_M or F_SM (1.2 to 1.9 GiB, section 1). Only (erasure) + (domain partition) makes the root's floor the framework floor F_fw (about 1.0 to 1.5 GiB), because then the root names only vtable statics and the group tags.

## 5. Predicted per-unit peaks (arithmetic)

Model: Peak = F + n x k (or n x 1.5 k for instances over both S and M). F_S = 1,229, F_M = 1,741 (the viewer-bounded 1.2 and 1.7 GiB), F_SM = 1,946 MiB; k = 55 / 93 / 131. Instances n from the earlier carve (named, counted by reading).

Six-leaf stage (existing, not changed here):
| Unit | n | F | low (k 55) | mid (k 93) | high (k 131) |
|---|---|---|---|---|---|
| initial `🥚️init` | 12 over S | 1,229 | 1,229 + 660 = 1,889 | 1,229 + 1,116 = 2,345 | 1,229 + 1,572 = 2,801 |
| snapshot `📸️snap` | 10 over S | 1,229 | 1,229 + 550 = 1,779 | 1,229 + 930 = 2,159 | 1,229 + 1,310 = 2,539 |
| mutation `🧬️mut` | 12 over M | 1,741 | 1,741 + 660 = 2,401 | 1,741 + 1,116 = 2,857 | 1,741 + 1,572 = 3,313 |
| wire `🧵️wire` | 12 over M | 1,741 | 2,401 | 2,857 | 3,313 |
| cursor `🧹️disp` | 11 over S and M (x 1.5) | 1,946 | 1,946 + 11 x 82 = 2,853 | 1,946 + 11 x 140 = 3,486 | 1,946 + 11 x 197 = 4,113 |
| owners `🏛️own` | 9 over S and M (x 1.5) | 1,946 | 1,946 + 9 x 82 = 2,684 | 1,946 + 9 x 140 = 3,206 | 1,946 + 9 x 197 = 3,719 |
| root | 0 (consts, state) | 1,946 | 1,946 | 1,946 | 1,946 |
(1.5 k = 82 / 140 / 197.) All seven fit 4,096 at low and mid. The cursor leaf is the one unit that can cross it at the high calibration (4,113, 17 MiB over); none reaches 1,536. Critical path: leaves in parallel about 100 to 130 s, owners about 90 s, root about 30 s: about 250 s against the 318 s baseline (carve document).

Erased core (3.4): initialization root 1,946 + 20 x 9 = 2,126 (low, mid, high with F_SM 1,500 / 1,946 / 2,300: 1,680 / 2,126 / 2,480).
Snapshot-state domains (2.2): 1,240 to 1,600 (table above). Mutations domains (2.3): 1,100 + 17.5 to 20 x n: 1,520 (n = 24) to 2,140 (n = 52).

Carving entries to write (format of section 0), only with measured numbers and only for units above 1,536: for the six-leaf stage the entries would read, for example for the mid case, `{ crate: "semio_s_artifact_energy_model_initialization_cursor_authority", target: "wasm32-wasip2", measuredMegabytes: <measured>, budgetMegabytes: ceil(<measured> x 1.1), action: "split-families" }`, one per leaf above 1,536 (all of them at mid), and the old `semio_s_artifact_energy_model_initialization` entry (5,600 / 6,160) is removed when the root measures at or under its budget of kind. The crate names carry the underscore form of the packages named in the stage (`semio-s-artifact-energy-model-initialization-<name>-authority`). The same for snapshot-state domain crates that stay above 1,536 (expected: none to two).

## 6. Measurement plan (after the release; one compile at a time; one compiler thread)

Order matters; each step decides the next. Record peak MiB (`/usr/bin/time -l`), wall, CPU, emitted bytes. The recipe must be the one the unit ledger rows use (`release+lto-off`, 16 codegen units, wasm32-wasip2) so results are comparable with the table in section 0; the schema asks for the peak at one compiler thread (the bound runner).

0. Read-only first (no compile, can run at any time): print the ledger rows for the Energy crates and the viewer from `.cache/b/r/m/components/build-telemetry/units.jsonl`, and the effective rustc flags of the lean recipe (opt-level, share-generics, threads) from the same rows or from the recipe definition. Decide whether `-Zshare-generics` can be enabled for these units: if yes, repeat steps 1 to 3 once with it on; it is the cheapest lever.
1. Timed baselines on the live tree, in this order (each alone, host quiet): `/usr/bin/time -l repo cargo --store=shared --configuration=release -- build -p <crate> --target wasm32-wasip2` for (a) `semio-s-artifact-energy-model-snapshot-state`, (b) `semio-s-artifact-energy-model-snapshot`, (c) `semio-s-artifact-energy-model-mutations`, (d) `semio-s-artifact-energy-model-initialization`, (e) `semio-s-artifact-energy-model-viewer` (the floor reference, 1.9 GiB known), (f) one small mutation leaf crate such as `semio-s-artifact-energy-model-mut-zone` (M-leaf metadata cost, a reference for F with 7 variants), (g) `semio-s-artifact-energy-model-diff`. Dependencies are built into the cache first; each measurement is the unit's own compile, not the dependency chain.
2. `repo stage cargo <stage>` of the existing six-leaf stage (generator `energy-model-carve-stage.py`, run once, `--dry` already passes), unit by unit: first `🧵️wire` (M only), `🥚️init`, `📸️snap`, `🧬️mut`, `🧹️disp`, `🏛️own`, then the root. Seven points plus the baseline (d) give eight equations for the four unknowns F_S, F_M, F_SM and k (and the 1.5 factor): least-squares fit; the residual says how much is floor and how much is per-instance.
3. Compare to the viewer (e): floor F_SM is at most the viewer's peak. If the six-leaf root (which instantiates nothing, only names S and M) measures X, X is the empirical F_SM; every leaf's `peak - X` is its instance part.

Decision rule:
- R1. Every leaf and the root at or below 4,096 MB and the critical path no worse than 318 s: land the six-leaf stage. (The coordinator's first criterion.) Replace the initialization entry by one entry per unit above 1,536.
- R2. A leaf above 4,096: compute its instance share (peak minus X). If the share is more than half, split that leaf further (first candidate the cursor disposer, 7 methods, or a leaf per S/M type) and re-measure. If the share is less than half (floor dominated), more leaves cannot help: the erased core (section 3) is the only cut; land it, then the root has no leaves (3.4).
- R3. If the fitted F_SM is above 1,536 (expected): the 1.5 goal for any crate that names the whole S and M is out of reach; set carving entries at the measured value and treat 1.5 as reachable only for domain crates. The hard 4,096 is then the decision variable.
- R4. If baseline (a) or (c) is above 4,096, the domain split of that crate (2.2, 2.3) is mandatory and goes first; if (a) is between 1,536 and 4,096 it is a carving entry now and the domain split is the goal.
- R5. If share-generics (step 0) cuts initialization by more than 30 percent, prefer it over the erased core and keep the six leaves only if still above 4,096.

Independence and order of landing:
1. Independent of everything: the measurements (steps 0 to 3), the snapshot-state domain split (no framework change, no M), the six-leaf initialization stage (own crates, the Energy mutations crate untouched), carving entries (policy JSON). They can land in any order; run the six-leaf stage first because it is already generated and desk-checked, and its measurement is the cheapest decision data.
2. The mutations domain grouping depends on its retained blocker: either the quote entry points (their option 1) or the quote half of the erased core (3.3). It is the other agent's work; the only action here is to tell them the notes in 2.3.
3. The erased core is last and conditional (R2, R3); it replaces the six-leaf stage's leaves (they become unnecessary) and must not land beside them. Because this is greenfield, the leaves are deleted, not kept.
4. After the mutation groups exist, the erased core and the domain split compose: vtables are built per domain crate, the initialization root references eight vtable statics and no domain internals.

## 7. Risks

1. All peaks are estimates calibrated on one inconsistent set of old samples (up to 2x apart between profiles); the high case puts the cursor leaf at 4,113, 17 MiB over 4,096. The fit in step 2 replaces them.
2. The floor F_SM may be above 1.9 GiB (the viewer figure includes an app instantiation, so it is an upper bound only if the viewer loads M; it loads S and the diff; its dependence on M is not verified). If F_M is larger, every M-only leaf moves up.
3. A small delegating function can be inlined across crates (release, LTO off), putting the heavy callee back into the root: the six-leaf stage depends on `#[inline(never)]` on its delegations (check the generator); the erased core avoids the issue by construction.
4. The share-generics default depends on the recipe's opt-level, which I could not read; if it is already on, the per-instance model (k) double counts and leaves would not help; the measurement step 0 catches this.
5. The erased core touches the paid-retirement protocol, adds an unsafe boundary and about 35 non-test files; a hand-written `RetireOwned` impl missing the new item breaks compilation across products.
6. Domain splits need confirmed absence of cross-domain edges (records and leaf crates); `fields/branch` and `fields/key` enumerate all fields and might resist splitting.
7. The other agent's grouping stage was not found on disk; section 2.3 rests on their written finding. Concurrent edits of the mutations crate by them mean no assumption about its current shape should survive past their landing.
8. Carving entries: adding new crate entries conflicts with "the list may only shrink" unless each is added at the same time its parent entry is removed; the law test pins unique keys and the 10 percent headroom but not a count, so the net count may grow only transiently; confirm with the land gate before landing.

## 8. Alignment with grouped mutations (added 2026-12-05, desk-checked only, nothing compiled)

Inputs: `energy-mutations-grouped-2026-12-05.md`, `gen-energy-groups.py`, stage `/Users/ueli/Documents/semio-stages/energy-grouped` (read only; 60 families, one per `mut-*` crate, 306 variants, largest 8). This section supersedes the domain names of 2.1 and 2.2 and the "eight groups" of 2.3: the 60 families are the mutation level, and the state level uses the partition the code already has.

### 8.1 Corrections found while reading the sources

1. `snapshot-state` is already its own crate (`semio-s-artifact-energy-model-snapshot-state`, re-exported as `snapshot::state`). The measured 4,787 MiB (4,693 in `energy-snapshot-peak.md`) is the snapshot BEFORE that carve and includes the state module. Both halves are now unmeasured: state (its only build was killed after 4,004 s, no verdict) and the snapshot rest (root, `original`, `reference`, `structure`).
2. `EnergyModelState` already composes eight shared branch structs (`ModelIdentityState`, `ModelGeometryState`, `ModelMaterialState`, `ModelLoadState`, `ModelControlState`, `ModelSystemState`, `ModelGenerationState`, `ModelOutputState`, macro `state_group!`). They are the wire, diff and `fields/branch` partition. Use them as the state taxonomy (not the eight names of 2.1, which were cut by mutation-crate names and put `StateFenestration` in fabric; it lives in the geometry branch). Schedules (8 records, a graph leaf: only `ScheduleId` is referenced) are cut out of `ModelOutputState` into their own crate, giving nine state crates.
3. A leaf names `snapshot::reference::EnergyModelSnapshot`, which composes all branches, so a family can never drop the dependency on the whole snapshot. Domain crates shrink the unit that compiles the derives; they do not shrink a family's floor. Keep the one-to-one taxonomy for ownership and file tree; do not build per-branch traits to cut family edges.

### 8.2 Mapping, family to state branch (records touched, per the leaf field names)

| State branch (crate suffix) | Records | Families (crate alias minus `_mutations`) | Fam. | Var. |
|---|---|---|---|---|
| identity | 2 (Site, GroundTemperatureConfig; RunPeriod is external) | model (identity fields plus snapshot link slots for weather file and referenced model), site, site_ground, run | 4 | 19 |
| geometry | 8 (Zone, Space, Surface, Fenestration, ShadingSurface, SpaceList, ThermalEnclosure, AdjacencyPair) | zone, space, space_list, surface, surface_properties, boundary, enclosure, shading, fenestration, fenestration_geometry, glazing, shading_device | 12 | 59 |
| material | 4 | material, finish, construction, window_layer, window_layer_optics, window_layer_optics_visible | 6 | 31 |
| load | 7 | people_gain, people_gain_fractions, lighting_gain, lighting_gain_emission, equipment_gain, infiltration, leakage, ventilation, daylight_zone, room_air | 10 | 54 |
| control | 5 | thermostat, humidistat, setpoint, ideal_loads, ideal_loads_limits, zone_equipment | 6 | 35 |
| system | 5 | air_loop, air_loop_nodes, plant_loop, plant_loop_design, outdoor_air, load_center | 6 | 29 |
| generation | 7 | pv_system, pv_system_performance, battery, shw_system, solar_thermal, refrigeration, water_system, fault | 8 | 47 |
| output | 2 (OutputVariableSpec, SizingObject) | sizing, model_simulation | 2 | 8 |
| schedules | 8 | fixed_schedule, day_schedule, week_schedule, year_schedule, year_schedule_holidays, time_series | 6 | 24 |
| Total | 48 | | 60 | 306 |

Only one family crosses a branch: `model_simulation` (`AddOutputVariable`, `RemoveOutputVariable` touch output; `ReplaceAirflowNetwork` touches `system.airflow_network`); it is assigned to output (2 of 3 variants). Cross-branch references by id (surface to construction, gains to zone and schedule) are values, not type edges.

### 8.3 Snapshot-state crate split

Nine domain crates `semio-s-artifact-energy-model-snapshot-state-<branch>` plus the existing `snapshot-state` as thin root (`EnergyModelState`, `EnergyModelView`, `Rows`, `fields` composition, re-exports under `state::StateX`). Each domain crate owns its records, their diff patch types, read views and `fields/branch,key` entries (the diff and fields code stays beside the records; if it stays in the root, the root pays 48 patch types and rises from about 1.4 to 2.2 to 2.9 GiB). Cut order: schedules first (graph leaf), then output, identity, the rest. The `snapshot` rest needs no cut now: predicted 1.5 to 2.2 GiB (about F_S 1.2 plus original, reference and `ArtifactSchema`), measure it after the state carve; if above 1,536 split `original` (bridge, genesis, carrier) from `reference`.

Predicted peaks, MiB, 1,024 + r x records, r = 54 / 62 / 72 (calibration of 2.2, unchanged):

| Unit | Records | Predicted | Over 1,536 |
|---|---|---|---|
| identity | 2 | 1,132 / 1,148 / 1,168 | no |
| output | 2 | 1,132 / 1,148 / 1,168 | no |
| material | 4 | 1,240 / 1,272 / 1,312 | no |
| control, system | 5 | 1,294 / 1,334 / 1,384 | no |
| load, generation | 7 | 1,402 / 1,458 / 1,528 | no, edge |
| geometry, schedules | 8 | 1,456 / 1,520 / 1,600 | edge at r = 72 |
| state root | composition only | 1,300 / 1,400 / 1,600 | edge |

All far below 4,096, which also removes the hard-limit risk of the unmeasured state crate. Second cut if geometry or schedules measure above 1,536: geometry into fenestration (largest record, 24 fields) and the seven others; schedules into limits, constants, daily, weekly versus annual, time series, set.

### 8.4 Mutation side after grouping

60 family crates, each with a family-sized `M` (at most 8 variants): predicted 1,200 + 20 x n = 1,260 to 1,360 MiB (floor unmeasured, F_M-leaf guess 1,100 to 1,300), all at or under 1,536, so no domain tier between family and root is needed (the "at least 15 groups" of 2.3 is met by 60 families). Root `semio-s-artifact-energy-model-mutations`: 60 arms plus 306-entry `KINDS`, descriptor and native-action tables: predicted 2,600 / 3,100 / 3,600 (baseline 7,715; acceptance target in the grouped note: under about 4 GiB). Open risk 1 of the grouped note (inverse row conversion allocation) and 3 (`DslEnum` ordinal order) do not affect compile peaks.

### 8.5 Interaction with the six-leaf initialization carve (stage `e`)

- Does the carve still make sense: yes, but conditionally. The leaves instantiate framework generics over the root `M`; after grouping, M-typed bodies dispatch over 60 arms and call non-generic family cursors (compiled upstream), so the 306-variant payload dispatch is gone from every M-bearing instance. Residual: drop glue of the family payloads is still codegen'd downstream (no share-generics in release), so each M-bearing leaf still touches the whole closure transitively, but not the 306 match arms.
- Peak estimate (assume M-typed instance cost falls from 94 to 45 to 60 MiB and F_M from 1.7 to about 1.4 GiB; S-only instances unchanged):

| Unit | Before (section 5 of the carve) | After grouping |
|---|---|---|
| initial authority (S) | 2,300 | 2,300 |
| snapshot authority (S) | 2,100 | 2,100 |
| mutation authority (M) | 2,900 | 1,900 to 2,200 |
| operation wire authority (M) | 2,900 | 1,900 to 2,200 |
| cursor authority (S and M) | 3,400 | 2,700 to 3,100 (largest leaf) |
| owners authority (S and M) | 3,200 | 2,600 to 3,000 |
| root | 1,900 | 1,700 |
| Unsplit initialization crate (no `e`) | 8,205 | about 5,500 to 6,500, still over 4,096 |

So the grouped stage alone does not clear the hard limit for initialization; the six leaves still do, with about 1 GiB more margin. No leaf reaches 1,536 (floor F_SM 1.9 GiB for the S and M leaves), so each leaf above 1,536 is a carving entry; the S-only leaves (2,300, 2,100) are also above it.
- Files touched by BOTH stages: none by path. Stage `e` touches `🌱️initialization/🦀️.rs`, its `Cargo.toml`, the model workspace `Cargo.toml`, `📋️build-owners.json`, 6 new crates and one test; stage `energy-grouped` (146 bases, 154 files) touches 7 framework crates and files, 60 `mut-*` libraries, 55 `mut-*` manifests, the mutations root `🦀️.rs` and the editor `🎮️commands/🦀️.rs`; neither lists `Cargo.lock`. Shared by consequence: the `Cargo.lock` of the model, bridge and hub workspaces (the grouped stage also pptx), regenerated by `repo stage lock`, so the second stage to land must re-lock. The nine-crate state split also edits the model workspace `Cargo.toml` and `build-owners.json`, the same two files as `e`: serialize those two landings, re-checkout both files each time. Semantic contract between them: `e` needs only the paths `EnergyModelMutation` and `EnergyModelMutationPreparationFactory` (kept by the grouped stage) and asserts layout equality of its newtypes with the framework factory sizes (unaffected, quotes are the root's by construction).
- Landing order: (1) grouped first (biggest peak, 7,715 MiB and 467 s, is cut there, and it lowers every M-bearing leaf of `e`); (2) measure the unsplit initialization crate once after the grouped landing; if at or under 4,096, drop `e` (do not build it); otherwise (3) build and land `e` (`energy-model-carve-stage.py` needs no regeneration, since no base file overlaps; it asserts single-match edits and fails loudly on drift; re-run `repo stage lock`; re-measure the leaves, since the keep rule predictions above replace the old ones); the snapshot-state split is independent of both and may go in any slot except that it must not share a landing with `e` (workspace files). If the grouped stage stalls in verification, `e` may land first unchanged; then the grouped stage only re-locks. `e` does not need regenerating in either order, only re-measuring.

### 8.6 Carving entries to record (format of section 0; measured numbers replace every `<m>`)

Policy today holds three Energy entries (snapshot 4,464 / 4,910, mutations 7,089 / 7,798, initialization 5,600 / 6,160), none for diff or viewer although both measured above 1,536. After each landing and its measurement, replace the parent entry with the children above 1,536, `budgetMegabytes` = ceil(measured x 1.1), `action: "split-families"`, target `wasm32-wasip2`:
- remove `semio_s_artifact_energy_model_snapshot` when the state crates and the snapshot rest are measured; add `..._snapshot_state_geometry`, `..._snapshot_state_schedules` and `..._snapshot` (rest) only if measured above 1,536 (expected: 0 to 3 entries).
- replace `semio_s_artifact_energy_model_mutations` by one entry for the root (predicted about 3,100, budget about 3,410); no family entry expected.
- replace `semio_s_artifact_energy_model_initialization` by the leaves above 1,536 (`..._initialization_cursor_authority` about 2,900, `..._owners_authority` about 2,800, `..._mutation_authority` and `..._operation_wire_authority` about 2,000, `..._initial_authority` 2,300, `..._snapshot_authority` 2,100) and no root entry (1,700 predicted, also above 1,536: add it if so measured).
- add now, from the 29 Nov log (release): `semio_s_artifact_energy_model_diff` 2,012 / 2,214 and `semio_s_artifact_energy_model_viewer` 1,939 / 2,133 (viewer is the 1.9 GiB floor reference); the law test pins unique keys and 10 percent headroom only (risk 8).
