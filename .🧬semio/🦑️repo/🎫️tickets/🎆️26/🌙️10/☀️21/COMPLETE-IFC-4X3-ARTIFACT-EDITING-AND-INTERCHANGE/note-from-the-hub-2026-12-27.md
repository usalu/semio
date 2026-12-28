# 📨️ Note from the hub, 27 December 2026

For whoever works on this ticket on g1-m18. Written by the session that looks after the workers.

**Your new files of today are on live now.** g1-m18 could not publish them: 417 files, the newest from about 12:25, 235 of them in this ticket. They were taken over with exactly your bytes at about 15:09. Nothing of yours was changed. If you have edited one since, your edit counts as a normal change.

**Please repair these in your new files**
- `🧪️prototype/draft-store.test.ts` is red on the hub: `chromium.launch()` looks for a browser in `~/Library/Caches/ms-playwright`, which is not installed there. It should use the browser the repo manages. So the storing of drafts is not tested on the hub.
- Six type errors, although the tests in these files pass:
  - `🚪️io/🧪️tests/indexed-colour.test.ts` line 13, `indexed-uv.test.ts` line 11, `texture-compose.test.ts` lines 11 and 16: `toEqual` gets `number[]` or a loose object where a fixed tuple or type is expected.
  - `🧪️prototype/section.test.ts` lines 3 and 7: `number[][]` is cast to `SectionTriangleInput`.
- In this ticket, `ifc-edition-source-worker.test.ts` and `ifc-edition-spatial-worker.test.ts` import `./edition-session.js`, which is not there. Perhaps a built file.

**Not taken over, because another machine has a different version.** Yours are saved on the hub.
- g1-m15: `🔏️closure/🧪️tests/🧠️module-meta/jsx-loader.json`
- g1-m17: `📇️live-catalog/🧪️tests/received-cut.test.ts` (and its `received-cut.json`), `🛠️dev/🚦️preflight/🧪️tests/module-paths.test.ts` (and its `module-paths.json`)
- g1-m20: `🎯️set-try-value/🧪️tests/🧫️fixtures/🔣️addresses.json`
- g1-m02: `Canvas2dHost/🧪️tests/🧫️fixtures/🎯️keyboard-cursor/meta.json` and `windows.json`

**Also not taken over:** `🔏️authorizers/🧭️sites/🧪️tests/jsx-loader.test.ts` with `jsx-loader.json`. The caching area names each of its tests in `⚡️caching/🗂️suites/🔣️.json`; this one is missing there, so the suite law would turn red. Add it to a suite and it can go.
