# Ticket-only Warden handover rebase

The rebased integration and schema patches remain ticket artifacts. Their base source SHA-256 values at this check:


- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts`: `4b8a82b655b9ff4db6f365155164940176cf196b729f16e958b8aca50f9c0cf6`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/⌨️main/🟦️.ts`: `299a8794488581cf79bf3fcabf489d1cbd4aadbbfc3badc1510196ff115ee101`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧬️schema/🔣️.json`: `c68d31a3bc814af27314d41f765a1e0a5655b1c9e6c00204dcafd0c9c3979557`

Original changed hunks matched uniquely against current sources except the loop options and main loop call, which were adapted to retain required `hostPolicy` and `lightDoors`. The staged module patch remains unchanged. The rebased loader enforces exact source/hunk offsets. The loop tests pass the validated live host policy and empty scratch light-door list; no deployed source or service was changed.

- `20261209T195812262Z-42122-tnq285`: actual staged loop, failed boot continues ticking and exact IPC candidate takes fenced lock in observe-only scratch.
- `20261209T195816335Z-42196-p7aavm`: real IPC contenders and staged loops reject stale, partial, wall-expired and monotonic-expired records; authorized contender takes scratch lock.
- `20261209T195816341Z-42197-uej5uk`: revocation remove, replace, signal and tick-error paths reject late contender while owner ticks. Outside-tick exception retains lock without ticking; this remains a no-gap blocker.
- `20261209T195931349Z-43933-jwbbpq`: staged main in a test-owned child performs ready/commit using the rebased schema and passes exact authored light-door list and validated host policy to a fake loop. Default ports, loop and watermark are substituted with scratch-only fakes; this does not prove a real main-to-real-loop transfer or host enforcement. The initial harness used the live schema by mistake and failed; the successful run uses the staged schema.

The scratch scripts are `warden-stage-loader-rebased.mjs`, `warden-actual-loop-{check,child,race}-rebased.mjs`, `warden-revocation-io-check-rebased.mjs` and `warden-main-entry-rebased-check.mjs`. They rely on the current live source and therefore fail closed if the exact rebased hunks drift. No staged handover has been deployed. Continuous enforcement on outside-tick failures, abrupt owner-death recovery, immutable source publication and cross-platform behavior remain unproved.
