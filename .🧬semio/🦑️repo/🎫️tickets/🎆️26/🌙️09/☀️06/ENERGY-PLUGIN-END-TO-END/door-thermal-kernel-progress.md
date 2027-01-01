# Door thermal kernel progress

The surface builder now uses a shared opaque-construction routine to resolve ordered materials, allocate and create the finite-difference chain, and carry the first and last layer face properties. It reserves both layer vectors and node vectors fallibly and uses checked node counting. Existing surfaces run through this routine. It can also construct the distinct wall and door assemblies once their surface records are mounted. The neutral fixture checks a two-layer massless wall and a two-layer massive door against independent high-precision mathjs arithmetic and Ajv in `20261231T180024576Z-98864-68rml5`. The native test checks the chain conductance, total heat capacity, layer face ordering and the existing no-door precompute path. Native tests are still queued.

The new retained opening-partition cursor examines one rectangle or one earlier rectangle per step, allocates no comparison output, preserves family-plus-ID identity, checks containment and projected area, and distinguishes touching from overlap. Its neutral 8-case fixture passed independent polygon-clipping and Three.js checks in `20261231T180339911Z-7063-cy7ysn`. The model's synchronous door validation uses this owner on proven axis-aligned authored rectangles, with a sorted O(n log n) sweep, and emits OpeningOverlap for a proven positive overlap. Unproven arbitrary polygons and implicit openings are left to their existing model rules. Geometry and model test closures passed source admission in `20261231T180744513Z-20770-2do1w1`. Native cursor and direct validation tests remain unrun.

The domain schema now declares the existing eight door refusal messages and the overlap refusal. All nine codes, identifiers and English/German texts matched the Rust session source in `20261231T180818102Z-25340-ckd4kj`.

Door heat-balance support is still disabled. The staged model and kernel need full mixed-opening placement, cutouts for solar and sky radiation, construction/state allocation, result identities, interzone energy accounting and native solver comparisons. No source or independent fixture here demonstrates working door heat transfer.

### Funded host construction staging

The retained surface precompute path now quotes one opaque construction layer per funded turn and retains only scalar quote state. Publication checks the polygon and thermal-chain capacity before allocation and checks actual retained capacity against the grant before inserting the surface. The simulation precompute branch accounts the actual receipt. Native tests cover grant refusal without cursor movement, serializable checkpoints, thermal-chain values, and surface publication. The runtime door-thermal refusal remains active: this work does not yet partition a host surface, account door solar or assign door solver states.

The final surface materialization still builds the full polygon and thermal chain in one turn, with a single capacity grant. This is not a generally bounded implementation and may stall for inputs exceeding the caller's maximum grant; this is a release blocker to resolve with incrementally retained construction and polygon storage. The existing surface path must not be presented as fully bounded or door-ready.

Source admission preflight passed run 20261231T182649072Z-96600-q88ct9 (precompute 1823/4000 active lines, simulation 3967/4000). Independent Ajv/mathjs opaque-chain fixture passed run 20261231T182653145Z-97349-ithet8 (1 test, 5 assertions). Native Rust tests for these latest edits have not run; the coordinator's existing build queue owns native compilation.

### Live regression protection

The simulation job calls the existing step_with_geometry entry point again. Its internal unlimited grant ensures a face cannot indefinitely yield just because its polygon and chain exceed the batch grant; assembly quoting still advances layer by layer. The funded step_with_geometry_funded API and grant-denial/receipt tests remain available for further development, but are not used by the live job. Live face allocation consequently has the prior unbounded and unaccounted behavior; it is not production-ready under the retained-work contract. The door runtime refusal remains active. A native compile and execution of the latest tests is still required.

### Opaque door partition record

The precompute aggregate now owns a typed opaque door table, with separate host and zone IDs, measured area, ordered material chain, and face optical properties. A crate-private offline staging method covers exactly one authored opaque exterior door, no host windows, and refuses repeated staging. It validates containment and assembly, stores the door record, and deducts its measured polygon area from the host. A native law uses the independent EnergyPlus 25.2.0 distinct-assembly fixture to check gross/net/door areas and each construction's conductance; it does not claim the engine has simulated the reference heat rates.

This is not yet a registered funded job stage: staging allocates synchronously and the door record is not consumed by heat balance, solar, radiation enclosure, state or results. The model and simulation door refusal is unchanged. The method is crate-private so callers cannot accidentally run the incompletely partitioned model. Full grant-bounded placement, multiple windows/doors, glazed and interzone cases remain open. Source admission passed 20261231T184758092Z-68072-jzileb (1882 active lines). The new native law has not been run while the coordinator's native build is queued.

### Mixed opening bay census

The scene places host windows first, then doors. Precompute's model-level window placement formerly counted only windows, while the builder's host census did the same. Both now count all windows and then doors on the same host; the builder visits one additional door per census turn. The count was renamed to opening_count. Explicit window rings remain untouched. Door simulation admission remains refused, so the mixed builder path is not a claim of operational door heat balance.

The language-neutral fixture checks centers on a 10 m host with two 1 m windows, with and without a door. Independent mathjs validation passed 20261231T185452694Z-85851-4fv56i (one test, two assertions). The added native law checks the helper and invokes the census directly behind the runtime gate, but is not yet run. Source admission preflight passed 20261231T185452707Z-85852-e2t2wi; a field rename followed with no size increase.

### Opaque conduction source slice

The actual wall balance now uses a shared opaque-chain reduction, preserving the prior expression order for absorbed and radiant terms. A door-specific source consumes the staged door record's own chain and area and accepts the same supplied exterior/interior boundary terms. A native law drives both source paths against the pinned EnergyPlus 25.2.0 distinct-assembly face temperatures and heat rates, plus analytic finite-boundary terms. EnergyPlus values came from run 20261231T190439605Z-42009-39jc7n; independent mathjs checking passed 20261231T190539742Z-56426-pan3rr. Source admission passed 20261231T190514783Z-50399-ottg0u (3998/4000 active kernel lines), followed by four lines removed.

The door source is not dispatched by a runtime enclosure face and thus is not live door simulation. Door state allocation, solar and longwave receivers, radiosity, settlement, result identity, funded construction and placement remain open; the public door admission refusal remains active. The native law has not been executed because the coordinator owns the native build queue.

### Opaque door temperature ownership and settlement

The direct SimulationKernel initializer now reserves a distinct surface-state row for each staged opaque door and initializes its node count from that door's own chain, rejecting an ID collision with a host. Existing opaque host settlement now calls a shared face back-substitution helper; the added native law drives that helper on the door-owned row and checks that the host row is unchanged. Offline partition staging also includes the door's node count in the precomputed maximum workspace width.

This is only the direct initializer and shared primitive, not retained EnergyJob initialization or door enclosure dispatch. No longwave/solar balance, door result accumulation or interzone behavior is claimed. Runtime door admission remains refused. The native law has not run; source admission passed 20261231T191803434Z-26747-zzmy0h (kernel 3997/4000 active lines, precompute 1934/4000). The exact existing wall substitution slice is preserved.

### Retained initialization ordering and paged-storage boundary

Precompute now exposes a typed allocation-free next-opaque-state source that merges sorted host and door IDs, returns each construction's node count and source family, and rejects duplicate IDs or out-of-range cursors. The neutral interleaved-ID fixture passed independent SQLite ordering in run 20261231T192801962Z-48531-vikffb. The direct initializer now performs the same ordered merge; its native law uses a door ID below the host ID. Native laws remain unrun.

An experimental retained initializer that charged full table and vector allocations was removed because it could indefinitely yield on the stock 64-item grant. No retained door initializer is mounted, and public admission remains refused. Framework PagedList supplies bounded page reservation, serde, value conversion and controlled retirement in separate modules; a real fix must integrate it into temperature states and ordered result backing, adapt the solver's contiguous-slice operations, and prove checkpoint/cancellation ownership. The requested 64-item cancellation law is not implemented. Final source admission passed 20261231T193124408Z-91311-pcm99k (kernel 4000/4000, sim 3959/4000, precompute 1965/4000).

### Isolated paged temperature owner

A separate temperature-state package now contains TemperatureOwner backed by the framework PagedList. Each original effect either reserves one page through reserve_one_funded or places one scalar through push_reserved_effect. Cancellation stops new work and retains the original pages, which may be returned to the caller for controlled retirement. The native law covers a zero-item grant, cancellation after 64 entries, serialization, and resuming a 257-entry vector under a 64-item grant. It has not been run or typechecked; no solver or retained job uses this package yet and door admission remains refused.

The 257-value fixture passed an independent SQLite check in run 20261231T193729135Z-61107-3p40ka. Tree-sitter Rust grammar passed run 20261231T193729137Z-61108-b5t9gg before the additional test-only denial assertions. Native Cargo was not restarted while the coordinator owns the build queue. Full effect-bank and controlled-retirement behavior, native serialization/checkpoint compatibility, and integration remain to be verified.

### Isolated staged-face initializer

The separate temperature-state package now contains a private initializer selecting an actual PrecomputedModel opaque-state entry, keeping host/door identity and its node count, and advancing the existing paged temperature owner under an original allocation effect. Both owners derive controlled-retirement ownership. A native law constructs staged host 30 and door 29, advances the 257-node door to 64 values, cancels and checks that a changed node count is refused. Rust grammar passed run 20261231T194917798Z-30937-fwcry9; native build and law remain unrun.

This remains an isolated building block. It checks row ID, family and node count but does not bind the exact original precompute source authority; a changed assembly of equal node count is not detected. Cancellation retains pages and makes a retirement cursor available, but this law does not yet drive paid retirement. No runtime or public door admission was enabled.

### Cancelled paged owner retirement law

The staged-face native law now passes the exact cancelled 64-node adapter into RetainedCloneClose, drives funded original retirement turns, checks each receipt and requires both original and retirement cursor to become empty. Rust grammar passed run 20261231T195058904Z-52840-huqhyc. Native compilation and execution remain pending; this is a written law, not verified execution.

Exact source authority is still not implemented. RetainedCloneRef::bind and RetainedCloneBinding require explicit funded binding and closure; the present ID/family/node-count check cannot reject a different source with the same shape. Public admission and solver integration remain gated.

### Original source authority owner

An isolated OpaqueSourceAuthority now owns a real RetainedCloneBinding. Bind and verify delegate to RetainedCloneRef::bind and check_binding_paid under an original effect; close delegates to RetainedCloneBinding::close_one and exposes its close demand. A native law creates two separately issued equal-shaped precomputed sources, binds the first, checks the second is refused, and drives paid closure. It has not been compiled or run. Rust grammar passed 20261231T195832245Z-51046-mn0qb0.

This owner is not yet attached to OpaqueStateInitialization; the existing initializer's shape checks alone are not authority proof. Its source custody and the paged value retirement must be composed before runtime use. Public door admission remains closed.

### Bound paged initializer composition

A private BoundOpaqueInitialization now composes OpaqueSourceAuthority with the staged paged state. It funds original binding and verification before reading or advancing the state, refuses a foreign original authority, and on cancellation closes the source binding and paged owner sequentially through their original paid close operations. Its native law uses two separately issued equal-shaped precomputed sources, fills 64 values, tests foreign-source refusal without advancing, and drives terminal closure.

Source admission passed 20261231T200248041Z-6984-jii0mc; tree-sitter passed 20261231T200248041Z-6985-dowkpa before a small typed end-state edit. Native compilation and execution remain pending. The composition is private and no solver, retained job or public door admission was enabled.
