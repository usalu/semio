# Visual support capture audit

Read-only checks on `/Users/ueli/.l/3f08/s/repo`, associated with adjacent receipt generation 845, digest `sha256:1e6b955f5cd941d54fea0432d7c72d81dfc8d4027453febbc391f43dd1e2489a`; graph planning run `20261229T171547722Z-78160-tg7al1` was active. Hashes below are point-in-time observations, not proof of an immutable whole-tree cut. No captured source was edited, service started, or build run.

## Drawing and sheet

Earlier recovery recorded root `df9c01db…`, sheet view `73d48b85…`, and drawing export `3964ad7e…`; current captured hashes differ: `IconRenderHost/🟦️.tsx` `785001e913663646d7c610f564b32cfed9b8516c7ef921a2bf33c1268e8b372b`, `🔍️sheet-view/🟦️.tsx` `45065d4dada7b4d83e26bce95105fac786b7d157c613ab364d144d2d75c66ba6`, `📤️export/📖️drawing/🟦️.ts` `1816865062be831bcb4fdf765b3e19ee0076f633d29e1eb101cacb16fb998557`. Sheet math still matches earlier `ce8b6c34e59ab8cb77c40d3ce61f525780fcc11e9310529fdc153c0efe735b42`. Thus the historical full suite cannot simply be attributed to current owner bytes.

Focused Vitest run `20261229T173327091Z-24518-4rw5vh`, using the existing recovered-renderer config, capture cwd, one worker and the live pinned Playwright browser path, passed all four captured sheet tests: independent Three.js geometry, interactive wheel/drag/keys/buttons, raster refinement and file-free Chromium rendering. Captured test hash `5b202c4029391fa5c50530b6c4bc7b9b113665c1ae0e5d61ef723e649acd1955`. This is focused evidence, not a full export or release build.

## Picture import

The captured picture-import owner `4fda7b0046deb8e89accc0a5da692304aa25bb642824c50e6c23acf600df3e1d` and WebP orientation owner `b60daaf38db299e25872019dff8a0309e33706150eb8b2601e6b72837f9306b4` match the previously recorded reviewed owners. Fresh capture tests passed: 18 neutral-fixture cases in `20261229T173245451Z-22629-kfyee1` and 8 Sharp-backed EXIF orientations in `20261229T173238081Z-22313-vjp80z`. Storage-full diagnostics are expected by the tested fallback cases. This validates the tested behavior, not an actual user import end to end.

## Spawned-session service

Captured request-service-operation owner `e82dccd987d52a548312f1f3c46278e29b989774a20338480045ced9939bd78d` differs from the prior recorded owner `06989c77…`; publication helper is `668e3221ac4c7366a0b393306031db737f27cc7293e8e3c65ed39e537da421f3`. Current source imports and invokes `publishAcknowledgedInputV1` and returns the actor view-state post result. Focused capture host-effects run `20261229T173302989Z-23467-3bvfr4` passed 9 tests and 36 assertions, including actor refresh acknowledgement and stale/unavailable Raster no-replay. This does not prove complete spawned-session end-to-end behavior.

No concrete release-blocking source defect was established in this limited audit. The installed repo reported a contract/schema mismatch and background reinstall during these runs; test outputs above report their own success. An initial broad filesystem search was cancelled as too slow; it yielded no completeness claim.

## Supplemental local-site failures

In exact-capture test run `20261229T173522261Z-29277-p80a7p`, the four held-model tests fail at `validateCatalogExecutionProtocol`, which compares the descriptor value against the channel pin, before their intended valid-binding assertions. `🔣️projection.json` supplies channel 28 for model/browser and 29 for the changed vector; the captured channel pin is 29 (SHA-256 `41bbf46e4e9e21a5cfbb74422657b6dbe74d9e4192fe15e0e49051eb184d3654`). These observed failures therefore identify stale versioned test data, not a browser/wasm receipt schema mismatch. An in-memory model and browser projection adjusted from 28 to 29 passed the actual `verifyOrdinaryBrowserBindingV1` with the original transpile receipt in run `20261229T173632653Z-33088-0i63ew`. That one positive probe does not replace rerunning all four cases, and the changed-vector value would also need to remain distinct.

Separately, captured checked-in Process extension component JSON files for concrete, robotic, wood, and metal declare channel 25. Wood Pack also decodes to 25; direct verification of that checked-in JSON/Pack pair fails earlier on semantic disagreement (`20261229T173648414Z-33686-93hind`), so no claim is made about the actual generated release descriptor. Whether a build replaces these artifacts remains unverified. No captured source was edited.
