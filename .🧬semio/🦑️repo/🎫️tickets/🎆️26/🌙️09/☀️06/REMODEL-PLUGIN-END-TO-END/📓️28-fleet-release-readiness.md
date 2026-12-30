# Fleet release readiness

Read-only `repo fleet why-not-ready` at 11:32 UTC reports g1-m22 fresh but degraded: its native frozen-release Cargo preflight reports `process.source.unresolved-module` with its file name truncated after `🏃️process/🏗️build/🌡️host-cap`. The diagnostic does not identify the exact remote file.

A local static relative-import scan under that directory found a genuine missing import in `🛡️warden/🧪️tests/🛡️grant-covers-life/🟦️.ts`: `./handoff.json` is absent. This is a plausible cause, not proof of the remote failure or its source revision. Other scanner hits refer to test-created helper source and need separate validation.

The same readiness command reports g1-m21 fresh but `scheduler-unavailable`, exit 2: scheduler registration could not be verified. Its advertised disk capacity is therefore insufficient to establish readiness. No remote run was started.

The missing local `handoff.json` was absent from HEAD and was reconstructed from the existing warden test contract: exact explicit grant or waiter, exact process births, one child, and wrapper at or below the bound. Nine neutral vectors exercise both sides and the boundary; the existing SQLite query independently checks each expectation. The real grant-covers-life suite passed 12 tests and 113 assertions. The precise remote unresolved source remains unverified.

At 12:36–12:37 UTC, m21 remained fresh but scheduler-unavailable; m22 remained degraded on truncated native preflight. Status showed m07 and m11 ready at heartbeat level, but authoritative m07 readiness returned store-unavailable and m11 returned launcher refusal `stage-held`. No exact-source, capacity-qualified and authorized browser-site worker was established. Fleet run help describes declared signed operations, not a proven browser-site dispatch. No work was scheduled.

The missing `🏗️build/📸️snapshot/🪪️producer-grant` is a dynamic import inside `withSnapshotProducerSourceV1`, the graph producer-marker path. The current direct browser-site route uses the frozen release lane and native generation collectors and has no current caller of that function. This does not prove a snapshot or static dependency scanner will ignore the dynamic import.

## 13:16 UTC recheck after local APFS refusal

`repo fleet status --section=workers --json` returned a partial worker section with the explicit five-second reader timeout. Its summary counted 14 ready workers, which is not sufficient evidence of current authorized native browser-site eligibility. The all-worker authoritative `repo fleet why-not-ready --json` returned `store-unavailable` and no workers. A separate bounded `repo fleet why-not-ready g1-m21 --json` did answer with a fresh launcher refusal `stage-held`, and an unknown expected binary identity (observed generation `39484b1c4438ac2eaa17724ac2279235eab1b5fba65ad3c6c4dd355d52373623`). This is a changed blocker from the earlier scheduler-unavailable observation, not an admission.

The partial status now exposes g1-m22's frozen-release preflight error in full: unresolved module `peaks` from `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🦀️.rs`, reference `766da556`. This is a reported remote fault, not proof of its current checkout content or current admission.

`repo fleet run --help` describes signed declared operations with worker/platform/capability selection; it does not establish a declared native `dev browser-site` action, an authenticated exact-current-source receipt, or transport of both the issued candidate and independent core for the local verifier. No eligible Darwin or Linux worker with all of these conditions was established. No remote action, credentials, or store was changed and no known failed build route was retried.

At 13:45 UTC the fresh authoritative records again refused m21 as
`stage-held` and left m22 degraded on frozen native source preflight. The
current local repository Rust source-closure reader resolves the previously
reported `peaks` module and its actual mounted source on macOS. This
distinguishes the live local source from the failing frozen remote
observation. No authorized current native site action was scheduled.
