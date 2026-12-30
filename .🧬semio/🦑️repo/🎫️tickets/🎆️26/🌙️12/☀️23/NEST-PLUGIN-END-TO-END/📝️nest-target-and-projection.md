# Target editing and 2D layout projection

Selecting the linear target exposes its vertices as layout handles. Dragging a vertex recomputes placements with the provisional curve using the existing linear solver. The original projection remains fixed during the interaction. The editor rejects changes that would collapse a run or invalidate an existing pin. Release emits one conditional mutation, and cancellation leaves the curve unchanged. The inspection panel also retains coordinate editing.

Linear group and vertex gestures now apply a mutation conditional on the original linear plan. The 3D resize gesture applies a mutation conditional on the original target shape. The two mutations retain unrelated fields from the application-time document, and their inverses guard against later geometry changes. General whole-record edits still have their original replacement semantics, including changes made outside these gesture paths.

The 2D layout now indexes projected sheets by stock ID and copy and flattens each source outline and its holes once per batch. Painting and picking share the projection implementation. Rectangle and turn geometry retain the existing posed coordinates. The report uses the optional configured work limit as defined by the snapshot contract.

## Verification

- The linear target fixture compiled and exercised the production drag and vertex hit functions against the linear engine. An independent Three.js calculation confirmed the valid move, rejected degenerate run and resulting placement counts.
- The projection fixture checked shuffled sheets, mirrored and rotated parts, holes and an absent stock copy. The Rust harness compared indexed output with per-row projection. Three.js independently reproduced the bounds.
- On this host the isolated optimized projection of 25,000 placements on 5,000 sheets ran in 4.0 ms, versus 140.4 ms for per-row lookup in the same harness. The run measures projection only, with straight-sided fixture geometry. Canvas drawing and solver work are outside that measurement.
- SQLite and JSON Patch validated the conditional transition and inverse cases. Ajv validated the two mutation payloads and rejected eight invalid payloads. Thirteen targeted Rust files passed parser-only validation. Full mutation, editor and browser integration tests remain unverified.
- The actual native compiler reservation remains queued. The workspace had 11.79 GiB free at this verification, below the previously observed release floor. Available external mounts and fleet hosts did not provide a validated release route. The previous checkout build remains in place.

## Supporting evidence

- [Projection harness](planar-projection-check.py)
- [Projection oracle](planar-projection-oracle.mjs)
- [Target drag harness](linear-target-drag-check.py)
- [Target drag oracle](linear-target-drag-oracle.mjs)
- [Guarded linear mutation](linear-group.md)
- [Guarded 3D target resize](📝️nest3d-target-resize.md)
- [Mutation schema validation](conditional-mutation-schema-check.cjs)
- [Release storage and admission](release-storage-admission-followup.md)
