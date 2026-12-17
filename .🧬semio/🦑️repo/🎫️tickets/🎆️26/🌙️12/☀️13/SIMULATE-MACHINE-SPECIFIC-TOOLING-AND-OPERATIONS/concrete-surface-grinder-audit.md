# Concrete Surface Grinder Neutral Contract

The existing `surfaceGrinder.grind` catalogue supplies a 250 mm pad diameter and 5 mm requested depth. The ticket-only fixture preserves both values and models a cured, aligned rectangular slab with an authored full-footprint support and confirmed extraction. The neutral planner admits one straight +X feed of a level, full-face circular pad and keeps the entire pad and dust shroud on the selected top face. The carried body may extend beyond the slab, but its conservative swept envelope and the pad and shroud sweeps must remain clear of every other live member. The platform and extraction are explicit assumptions; neither proves actual hold-down force or a functioning extraction system.

The assumed calibrated operation removes a flat uniform layer inside the swept pad footprint. This deterministic geometric model requires each incremental pass to be at most 1 mm and uses five nominal passes to reach the original 5 mm requested depth. It does not claim that a real abrasive process will achieve this tolerance or finish. The exact idealized footprint is a capsule: area = diameter × feed length + π × radius². A 0.6 m feed yields 0.1990873852123405 m²; at 5 mm the modeled removed volume is 0.0009954369260617025 m³, leaving 0.14300456307393827 m³ from the specified 1.2 × 0.8 × 0.15 m slab. A future replay must construct and validate that closed rounded-ended subtraction rather than publishing an approximate or semantic-only loss.

`concrete-surface-grinder.json` contains 34 language-neutral cases. The ticket-only Rust planner and an independent Three.js capsule polygon and collision oracle each passed all 34, including translated stock, fractional final passes, one pass, insufficient web, pad or shroud overhang, unsupported slab, missing extraction, tilt, and neighboring hardware obstacles. The pass depth, shroud, body and support dimensions are modeled assumptions requiring explicit authoring or installed capability values. No native BRep operation, replay, UI or production source was changed or verified.


## Typed archive and replay staging

The typed measure is `ConcreteSurfaceGrind` (wire `concreteSurfaceGrind`); protobuf tags 59/62 and SQLite tables 145/146 follow Glue Press. The measure persists the selected axis, pass endpoints, platform bounds, support and extraction attestations and installed calibrated dimensions. The per-pass sequence is derived afresh from total depth and maximum pass depth. Original pad and depth defaults, ranges and rules are preserved in the Concrete Rust, JSON and packed catalogue; added tooling settings are labeled as assumptions.

`compose-concrete-surface-grinder-archive.mjs` overlays the Glue archive with wire, records, catalogue, Flow, semantic and SQLite projections. A real SQLite round-trip law passes 183 assertions, including binary64 words, signed fields, foreign keys, invalid witness and forbidden pose.

`compose-concrete-surface-grinder-replay.mjs` additionally stages the planner and local capsule Boolean, closed-solid and precision-volume gates, revision-bound selection, occupied-neighbor checks and a native replay law covering shifted stock, geometry and witness refusal. It passes guarded composition, path-length and rustfmt parsing. Neither native typechecking nor the actual BRep operation has been run: the operation must remain unmounted until those gates and resource/source census pass. The model describes an ideal uniform calibrated removal, not a measured physical guarantee.


## Editor staging

`compose-concrete-surface-grinder-editor.mjs` composes after the Glue Press editor and source-owner carves. The arm form requires a finite positive feed, finite platform bounds, explicit support and extraction; fixture readiness is bound to the selected member revision, cursor, installed settings, machine and capability. Invalid re-arming clears prior readiness. Direct and retained pointer insertion call the same certified placement and capability rules. The preview draws each calibrated rounded capsule level, selected stock, platform and conservative pad, shroud and housing sweeps.

The grouped transient schema is closed and AJV checks the concrete discriminator, vector arity, boolean types and machine/capability identity inputs. The staged mounted App law covers refusal, invalid re-arm, selected member movement, cancellation, invalid edge, valid pointer and direct command. These are source/syntax and schema checks only: native/App execution has not run. The Grinder App law now has its own Cargo test target and an explicit broad-workshop coverage row; additional cumulative source-owner limits are being checked before mounting.

The full Glue, Grinder and Spray candidate exceeds the modes source admission at 263,521/262,144 bytes; workshop is 261,501/262,144 bytes. A modes owner split is required before mounting.
