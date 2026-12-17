# Window Reset And Playback Browser Recovery

Recovered `fem-results-playback-smoke.ts` from its recorded constructor and the latest recorded forward-step tolerance. It takes `2d` or `3d` followed by a local origin, reads the component receipt and refuses an unexpected `FEM_EXPECTED_DIGEST`, focuses the Results window, and checks scrub, step, forward play, pause/reopen, and Once endpoints from the existing `🔣️direction.json`. It exercises a focused Results window; this script does not itself prove isolation between two Results windows.

The only full surviving reset source snapshot was earlier than the later receipt and camera instrumentation edits, so it is preserved as `fem-window-reset-smoke-early.ts` and is not represented as the previously verified final test. It takes `2d` or `3d` and an isolated local URL on port >= 6130; it changes the Results source, dispatches Model reset with `{win:"model"}`, then uses the Results reset button and checks that the other view and document roster remain unchanged. Its image-hash camera assertion predates later reliability fixes and it is not safe evidence of the final result.

The exact neutral `fem-window-reset-law.json` was recovered. An independent Ajv and JavaScript baseline passed all four addressed-window isolation vectors. Bun parsed both recovered TypeScript scripts. No browser smoke was run and no component receipt was changed. The final reset script and a true two-Results-window playback test remain unavailable in the recovered full-source evidence.

## Verified reset smoke

`fem-window-reset-smoke.ts` now pins the served receipt before and after the run. The 2D lane pans and waits for the published Model camera; the 3D lane uses the selected-node Focus action and compares rendered view/projection matrices. Each checks that Model reset preserves the selected Results source, then Results reset preserves the Model pose and document roster.

Both stable origins passed against `916549aa0f0f257af6c4a59851e5a895ee78e8b6be7a1c64dee92b9742e8f465`: 2D at port 6097 and 3D at port 6098. The 3D pan-specific attempt changed rendered matrices but did not observe a published camera update, so the passing 3D result covers the persisted Focus path rather than pan publication. Invoke with `repo tools exec --light bun -- <ticket>/fem-window-reset-smoke.ts 2d http://127.0.0.1:6097/` or `3d http://127.0.0.1:6098/`, with `FEM_EXPECTED_DIGEST` set to the expected receipt digest.
