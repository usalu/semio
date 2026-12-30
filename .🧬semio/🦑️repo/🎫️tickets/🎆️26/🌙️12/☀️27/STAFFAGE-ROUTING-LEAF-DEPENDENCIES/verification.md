# Routing leaf dependencies

Viewpoint identifiers and predicates now live in a small shared leaf. Routing imports the leaf while the complete viewpoint module retains its existing public exports. The screen and drawing pipeline import their common fourteen-second flow duration from a pure timing leaf; flow only imports the pipeline's frame type.

The address suite passed all 26 tests before and after the extraction, including planar and spatial viewpoint parsing, platform URL comparison, unknown fallback, and equality of screen/drawing flow defaults. `imports.cjs` follows relative static runtime imports after TypeScript erases types: it visited 33 modules from routing and found neither the full viewpoint module nor the drawing pipeline. This excludes package aliases and dynamic imports; it is not a production bundle-size measurement.

`repo test-file` exited 75 without executing because the installed runner reads capacity ledger format 10 while an active row uses 11; blocker g1-m03-472 records it. Native Vitest was used as the authorized fallback. Typecheck status is recorded below after the concurrent environment extraction settles.

After the concurrent environment extraction settled, the native TypeScript project check passed. The viewpoint and flow suites also passed 47 tests; jsdom emitted canvas-not-implemented diagnostics during the run. The new leaf and its consumers are frozen for the next release.

## Air settings and camera follow-up

The address codec now imports a leaf that owns flow layers, wind and tracer settings. Shared drawing defaults move with their original values to the owning transport and depiction leaves. The full flow module still supplies timeline and frame functions to consumers that draw the field. Route and persisted camera parameters similarly reach only the camera preset table and predicate.

The TypeScript-transpiled import trace visited 35 relative runtime modules and reached none of the full flow, spatial, viewpoint or drawing pipeline modules. Four targeted React suites passed 60 tests, including the new camera and renderer-default round trip. The initial typecheck reported six concurrent errors in the shared UI locale schema. An independent ticket is correcting the missing schema entries before combined release verification.

Actual combined-release attribution placed both `🏗️structure/🟦️.ts` and `🧮️evaluation/🟦️.ts` in a separate rendering chunk outside the single static site entry. In the previous release, those source modules accounted for 61,373 and 56,858 rendered bytes in the entry. The combined release also defers the packed catalog manifest, so its total startup transfer savings reflect both changes.
