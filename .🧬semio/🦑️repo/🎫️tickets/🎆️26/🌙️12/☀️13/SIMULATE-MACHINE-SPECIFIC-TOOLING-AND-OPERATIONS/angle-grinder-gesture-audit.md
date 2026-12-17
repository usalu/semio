# Angle grinder gesture state audit

The live authoring path rejects the generic `addStep` route and exposes a direct action that requires one selected member, explicit clamp confirmation, a finite top-face pick, current capability ranges and the selected-piece physical plan. Pointer authoring requires the grinder arm action; the transient attestation is tied to the selected member's replay signature, insertion cursor and resolved installed settings. Pointer movement preserves that state; the ghost calls the same selected-piece planner and depicts wheel circles, guard, spindle, body, handle and virtual clamp. The retained pointer handler refuses absent/stale confirmation and delegates the final insert to the same direct handler. The resulting operation persists the clamp dimensions, station and feed.

A concrete revocation gap was found: arming the same already-confirmed grinder with `clampConfirmed=false` returned without clearing its previous transient attestation. The existing mounted law checked false only before true. `stage-angle-grinder-revoke.mjs` stages a matching-capability attestation clear and true→false→pointer refusal regression, with dry anchor and rustfmt checks. It has not been applied or compiled.

The fresh Grinder native replay and archive jobs were still running when inspected; no result is inferred from historical Forstner logs. The ghost's clearance boxes represent conservative swept bounds, while wheel outlines are sampled circles.

## Applied correction and verification

The transient confirmation clear and true→false→pointer mounted regression were applied after review. The direct live TypeScript SQLite grinder regression was also added and passed its focused run (1/1). The managed mounted workshop test is session 85754, logging to `🗑️generated/native-grinder-mounted-revocation.log`; it is queued behind the existing Grinder replay job and has not produced a native result.

The optional mounted Grinder session 85754 was interrupted at the coordinator’s request to release disk and its admission grant. It exited 130 during dependency compilation, after reaching the B-Rep kernel contract and STEP snapshot; it produced no test result or compiler error. The retained generated log records the last build state.
