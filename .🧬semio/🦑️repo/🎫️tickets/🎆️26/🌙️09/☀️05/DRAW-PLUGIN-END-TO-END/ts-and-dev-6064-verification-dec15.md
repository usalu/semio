# TypeScript package and dev app 6064 verification (Dec 15)

## Result
All acceptance criteria hold. No product fix was needed; no source file changed.

## 1. TypeScript package `@semio-tech/draw-js`
- Package: `✏️s/🔌️plugins/🖍️draw/📦️packages/🟦️typescript` (project `@semio-tech/draw-js`, targets `test`, `browser-acceptance`, ...).
- All 25 `*.test.ts` files under `✏️s/🔌️plugins/🖍️draw` (the 4 language-agnostic browser tests in `🧪️tests/🌐️browser` plus 21 owned tests):
  `repo capacity run --memory=1557 --cpu=1 -- repo test-file --json <25 files>` -> status passed, 25 passed / 0 failed / 0 skipped (7.6 s).
- Independent confirmation through the light bun tool (`draw-ts-tests-light-dec15.sh`): 25 files, 154 tests, 0 failures.
- `repo run @semio-tech/draw-js:test` (whole target) was attempted first. It failed twice on the host, not on a test: the nested graph-plan needs 2048 MB but the 1500 MB grant was too small, and the snapshot capture reported 109187 churning files. The file route above was used instead.

## 2. Dev app on port 6064
- Staged component: wasm sha `bee5dc8f...` (k16), from the prototype `receipt.json`.
- Serve: `SEMIO_DEV_STALE_COMPONENT_POLICY=serve SEMIO_VITE_HMR=0 SEMIO_RENDERER=react S_OS_PORT=6064 DRAW_JS_RENDERER_PLAY_PORT=6064 repo capacity run --memory=1380 --cpu=1 --jobs=1 -- sh serve-draw-native.sh` -> HTTP 200 on `http://127.0.0.1:6064/`.
  The first grant of 1500 MB was refused with a ceiling of 1431 MB, so the retry used 1380 MB.
- Browser acceptance (`draw-accept-6064-dec15.sh`, pattern of `journeys-30.sh` accept line, `draw-native-dev.ts ... browser-acceptance --serve http://127.0.0.1:6064/ --locale <l>`):
  - en: 13/13 steps (boot ... reload), `errors: []`
  - de: 13/13 steps, `errors: []`
  Canvas and panels rendered (layers and selection counts in report.json), and editor actions (copy, paste, cut, attach, rectangle, undo, redo, export) dispatched.
- Server stopped afterwards; nothing listens on 6064.

## Environment notes
The capacity gate was congested by another 2048 MB staging job and a 4255 MB cargo-growth request queued ahead. A 600 MB `test-file` grant stalled in "Waiting for full reservation", because the inner command needs more than the grant. After the fseventsd restart, 1557 MB (refusal ceiling 1607 minus 50) worked.

## Files
New: `draw-ts-tests-light-dec15.sh`, `draw-accept-6064-dec15.sh`, this file (all in the ticket folder).
