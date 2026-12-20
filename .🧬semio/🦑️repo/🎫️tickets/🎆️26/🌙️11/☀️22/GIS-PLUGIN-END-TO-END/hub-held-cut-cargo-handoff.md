# Hub Held Cut Cargo Handoff

Signed retained Hub run `20261220T081858473Z-69045-nzuou7` reached real retained overlay proof and trusted catalog preflight, then Cargo product-lane selection refused `compiler.original-source-cut-required`. The snapshot-only Host held the actual checkout but supplied only its root to the Cargo artifact provider. Product admission requires an invocation-scoped held-cut authority for a distinct source root.

The snapshot-only branch now borrows the existing ordinary held-checkout lane using the exact Host snapshot root and digest, invocation and control, and forwards that scoped token as `artifactLaneOrdinary` through the process-owned Cargo provider request. Its lifetime includes production, publication read and Host use. The separate live-origin branch still passes its existing live-origin proof and no ordinary token. Existing lane owner checks the physical snapshot and descendant control; no new receipt or authority was fabricated.

The existing neutral snapshot-host law was extended first and failed before the repair (`20261220T082111984Z-76384-qz32sx`). It now verifies the token, exact digest, ordered lifetime and publication binding with its SQLite oracle. Together with source-product tests it passed 4/4 (`20261220T082150954Z-78375-16cimi`). The separate release-source-lane test failed to load due a concurrent unrelated missing `nativeImageSparseGrowHostShortV1` export (`20261220T082130218Z-77317-6sy91i`); actual Hub end-to-end rerun remains with the coordinator.

Reviewed hashes:

- `🌎️hub/🚀️local-bootstrap/🏃️execution/🟦️.ts` `e91c3ab5f4abbae714f67a34d92eb14dc57c6e15b3cba36a6811fa809b8bad99`
- `🌎️hub/🚀️local-bootstrap/🎛️host/🧪️tests/snapshot-host.test.ts` `c3c76a6ac141ff289d02fb05cf4c388040ec686dfb66f2f11878e5bad5a9479b`
- `🧰️framework/🔨️modules/🏃️process/🧪️testing/🦀️cargo/🔌️provider/🟦️.ts` `af960cfa781affa389659aebd692b20090a93891b286758befb3d14310da1841`
