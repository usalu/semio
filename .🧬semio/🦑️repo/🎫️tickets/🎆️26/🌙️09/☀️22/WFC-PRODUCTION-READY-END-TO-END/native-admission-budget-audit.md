# Native admission budget audit

The held release log `🗑️generated/native-wfc-release-dec28-held-direct.log` reached 16,274 read operations at unit 1,134 of 1,217, after 9,282 reported files. It then reported `process.source.boundary-exceeded` for `semio-s-artifact-wfc-grid3d-snapshot` at 33 files against a 32-file limit. The subsequent `process.source.read-files-exhausted` for the rice terraces source is the underlying cause of that boundary error, not evidence of an independent global 16,000-read ceiling.

In `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts`, the cumulative read counters are progress telemetry; each unit creates fresh `seen` and `seenEmbedded` maps. The source read request's remaining file allowance is the selected unit limit minus its own seen count. `sourceBoundaryRefusalV1` wraps a file exhaustion as the crate boundary breach with the original error as its cause. The physical reader rejects a request whose remaining allowance is zero in `📖️read/🟦️.ts`.

No separate source-admission change or test run is warranted for this observation. The snapshot crate's source split is being handled separately; the native run should be repeated after that change.
