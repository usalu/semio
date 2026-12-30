# Touch travel observed only on release

A delayed single touch was always classified as a tap if no pointermove arrived, even when pointerup was far outside touch slop. This could generate a false double-tap when its endpoint was near a previous tap; with the real JsonLayersCanvasSession, a shape configured to release only after movement also lost its release. The mounted red cases reproduced both in 20261230T041810295Z-44853-7ynn7w.

The canvas now compares the final touch position to the held press: at or beyond existing slop it starts the held gesture, forwards one move at the release point, then releases without registering a tap. The existing tap, pinch and already-moving paths remain unchanged in source. The neutral fixture is schema validated and a SQLite count independently checks the false-double-tap expectation.

The initial post-change mounted suite was stopped by the host memory warden on swap-ceiling before any test ran (20261230T041829122Z-54491-am70e1). No real device or browser was run.

A narrow backend-independent Node oracle now executes the actual pressHeld and pointer-up handler bodies extracted in memory from the current TSX source against controlled canvas, recognizer and session ports. It passed 2/2 in 20261230T042021138Z-14700-rmanpk: release-only travel sends down/move/up, clears the previous tap, a later single tap stays single and the next nearby tap doubles, and the exact slop boundary is respected. This also checked no clashing tap reset after the synthetic move. The harness stubs gesture recognition and sessions and is not a mounted React or real session/browser test; the mounted green run was still outstanding at that point. The host reported danger and negative admission headroom before that check.

## Mounted verification after dependency recovery

The two originally failing mounted regressions now pass against the current source, including the real `JsonLayersCanvasSession` release path: 2 passed, 27 skipped, one Vitest worker, run `20261230T052625170Z-86377-u1qqjz`. Invocation: `repo tools exec --light vitest -- run --maxWorkers 1 --config '<ticket>/context-keyboard-focused-vitest-dec30.mjs' --configLoader native -t 'does not double tap when a touch travels only at release|settles a release-only touch shape through the real session'`. The second file in that config had no matching test and was skipped. This is mounted jsdom evidence, not a physical touch device or real browser run.
