# Touch cancellation selection

A touch press in select/orbit mode does not start a marquee. On pointercancel the common pointer-up handler previously reached padded instance picking and selected the object under the cancelled gesture. The fix excludes pointercancel from the padded pick while keeping the existing gesture recognizer, engagement, drag and marquee cleanup paths. A normal pointerup still selects.

The language-neutral fixture in `World3dHost/🧪️tests/⌨️menu-key/ownership.json` covers pointercancel and pointerup. The mounted host test uses the real fixture mesh and an independent Three.js camera projection for the hit point. Before the fix, the cancellation case selected unexpectedly and the normal release case passed, but the first run also emitted DOM mock geometry errors; the existing Three.js ref setup was added to the harness. A follow-up run with that setup was cancelled by the host memory warden before tests ran (critical swap pressure, run 20261230T010146909Z-50408-m2zuyj). The final code has not been verified by a completed post-fix run.

Run when capacity permits: `repo tools exec --light vitest -- run --config .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️28/GET-GL-TF-ARTIFACT-EDITOR-PRODUCTION-READY/menu-key.vitest.ts`. No browser or native compilation was launched.

The main session reran the two mounted touch cases in one Vitest thread after the guard and Three.js mock fixes. Both passed without the earlier mock errors, run `20261230T010413792Z-72923-3thbaj`. This is a mounted regression, not a full Pages browser journey.
