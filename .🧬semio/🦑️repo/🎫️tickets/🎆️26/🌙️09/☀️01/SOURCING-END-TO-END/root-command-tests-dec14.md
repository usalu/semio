# Root command tests (2026-12-14)

File: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧪️tests/🚪️root-command/🟦️.ts` (+ `🦺️admission.json`).

## Causes
1. "managed artifact producer...": the test extracts `buildRepositoryCargoArtifacts` from the caching `native-build/🟦️.ts` and evaluates it with hand-built bindings. The production function now also calls `retryArtifactCompilerTempfailV1` and (in its `check`) `checkResourceLeaseControl`; neither was bound. Fix: bind the real functions (imported from the framework admission `🔁️tempfail` and the leases module) instead of stubbing, and give the test a real `ResourceLeaseControl` shape. Production untouched.
2. "foreground admission queued-cancelled": not a regression from root-grant gating. The flat root request (768 MB, no minimum, so not elastic) is a small request of the declared light lane (`lightLane`: 2048 MB, max request 1024 MB): it is admitted at once whatever the available memory (2048 MB vs the 3276 MB floor in the test). The test assumed low available memory queues it. Only critical pressure (or a full lane) sends a small request to the ordinary queue. Fix: the case is now schema-first data, `🦺️admission.json` rows carry `availableMegabytes` and `pressure`; `queued-cancelled` uses `pressure: "critical"`, the test sample builds that pressure.

## Files
- `.../🚪️root-command/🟦️.ts`, `.../🚪️root-command/🦺️admission.json`.

## Results
- `repo tools exec --light bun -- test` on the file: 17 pass, 0 fail (before: 15 pass, 2 fail).
- No cargo build, no git writes. Temporary debug test removed.

## Open
- The Rust/Python twins of the light lane were not touched; no production change was needed.
