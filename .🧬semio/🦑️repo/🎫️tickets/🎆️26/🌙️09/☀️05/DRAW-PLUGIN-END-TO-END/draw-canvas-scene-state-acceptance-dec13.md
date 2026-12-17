# Draw Canvas Scene State Acceptance

The [guarded scene-state candidate](🗑️generated/wgpu-canvas-scene-acceptance-dec13.zip) adds a non-inserting Canvas mount snapshot and a batch acceptance method for the checked platform turn. The snapshot captures the component-bound registry slot, mount and camera owner state, viewport and framing revision. Acceptance validates every scene and checks registry capacity while it holds the scene and retirement authorities. A busy registry, stale camera, duplicate scene, retiring host, exhausted capacity, or failed surface callback leaves the prepared mount and controller ownership with the frame. Successful acceptance moves the preowned mount and camera identities and updates framing. The previous controller stays with the frame for retirement, and a pending dispatch flag records the accepted camera event.

The candidate also keeps scene-slot removal and the retirement record under the same retirement guard. This closes the gap where a new Canvas mount could observe a removed slot before the previous owner was recorded as retiring. The scene and retirement locks are acquired without waiting in the final platform path.

## Verification

- Three native tests passed with the exact staged acceptance module and registry/platform fixtures. They cover whole-batch acceptance, allocation-capacity and identity refusal, a stale viewport after live camera movement, denied surface submission, and busy scene or retirement state. SQLite 3.50.4 independently checked six batch cases. Run `20261213T033816923Z-14981-aez9wc`. Harness SHA-256 `af1dc1942856f21e6246a713b0f3d9631353f0b9713b04612a146ad41a040578`.
- Both staged Rust files parsed with the pinned compiler. The [coordinator comparison](🗑️generated/wgpu-canvas-scene-acceptance-peer-dec13.zip) matched both guards through 123,122 journal events and found no scoped local difference. Stage SHA-256 `40a57aed0977e4d7d8f5cbcf25d9033b62f0eb24bd28e7014e26771bf8382e35`. No shared source or signed artifact was overwritten.
- The [Canvas retirement slices](canvas-painter-retirement-slices-dec13.md) meter scope plans, source lists, raster requests, and group ancestry across cancellation turns. The [decoder frontier](canvas-raster-conversion-frontier-dec13.md) identifies the first-party stepped decode owner and the unresolved funded finalizer and cleanup.

## Remaining integration

The Canvas host still needs to construct the typed payload, transfer completed scene effects into a frame-wide owner before the shell resets its document cursors, and hand the frame batch into the [staged presenter callback](draw-final-surface-input-acceptance-dec13.md). The callback must publish accepted hit data through the same retained input witness and pass camera dispatch into its existing event path. No production Canvas route is activated by this registry stage. The registry fixture does not establish linked behavior or native mutex scheduling under a real GPU submission.

A source-matched linked build, real decoder and GPU runs, and signed guest validation remain open. The 03:38 recheck found zero ready or idle fleet workers, a scheduler HTTP 401, no serving sealed graph and a 13.35 GB local disk admission shortfall. No build submission, worker restart or cache deletion was run.
