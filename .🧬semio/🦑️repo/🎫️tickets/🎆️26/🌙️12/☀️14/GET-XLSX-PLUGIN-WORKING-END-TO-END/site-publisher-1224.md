# XLSX site with the repository's publisher (2026-12-24)

## Result (2026-12-25)

- Green in headless Chromium, English and German: job `00-site-prove-r6` (01:27, run by the coordinator on `xlsx-site-2`): first visit, open, edit, undo, Save File checked by openpyxl, reload brings the workbook back by itself, second visit from cache, no-JSPI notice; no 404s.
- Size: 204 files, 106.7 MB. First visit 32.2 MB transferred (editor page ready; the page itself says "about 38 MB"), second visit 286 KB.
- One earlier run (21:35) failed in English only: undo did not take back the last edit. German and the later run passed; the cause is not known.
- Later runs (`r7` killed, `r8` queued) are the coordinator's and are not judged here.
- Not verified: Firefox, Safari, phones, real GitHub Pages hosting, an accessibility audit.
- Live: the site test's browser-name check fails until the stage lands; `elements/🪪️shell-session` is still missing.

## Done

- Publisher brought into `xlsx-next` and `xlsx-site`: the new folders (`dev/🌐️site`, `🗜️packed`, site navigation, engine omission, published-page runtime base) plus only the publisher's hunks in the shell, Vite builder, shard worker and dev boot. Copying whole newer live files first (`closure.py`) mixed versions and broke job 04; `xlsx-run6` served as the unchanged base. Config check and export walk (`site-publisher-1224/exports.ts`) pass with 0 faults in both. The old `🚚️distribution/🌐️static-site` is removed from S.
- `✏️s/🧑‍💻dev/🎭️variants/📕️stdio-xlsx` (live, N, S): `🌐️site/{🔣️.json,icon.svg,xlsx.svg}` (en and de, `engines: []`, `budgetBytes` 300000000 until measured), `"site"` in the schema JSON, `engines` and `referencedAssets` in the Vite config, test `🧪️tests/🌐️site`.
- Staged in `features-large` (and applied to S): the boot screen said "Use a current version of Chrome or Edge" for a missing JSPI, which is wrong today; it now names Chrome and Edge 137, Firefox 153, Safari and iOS 27. The publisher's notice no longer adds a second alert on top of it.
- Jobs: `site/jobs/bundle.sh`, `prove.sh` (queued as `06-site-bundle`, `07-site-prove`); `site-publisher-1224/{publish,serve,visit}.ts`.

## Fixed while proving

- Shard worker lacked the packed loader (hunk never applied, worker generated before it). Applied, regenerated, loader verified against the published parts (182 MB core, hashes checked); `bundle.sh` refuses a worker without it.
- The stale general `stdio` program is optional for the XLSX editor: `OPTIONAL_XLSX_PROGRAMS` in the variant's session catalog (test added) and `trim-session.ts` in the bundle job. Without the trim the boot drops `stdio-office`, because a missing dependency removes the dependent.
- `/@react-refresh` in the built page: the refresh coherence plugin injected its dev preamble into builds too. Fixed and staged, with a test case (vitest; checked here by calling the handler).
- Omitted engines: their stub chunks had no owner in the distribution layout; `omittedEngineChunkNameV1` names them (staged).
- Opening a file failed with `natural-file.no-data-folder`: the older shell has no browser storage, so it now opens the file without keeping it and says so (staged). Documents therefore do not survive a reload in this bundle. Live has browser storage (`store/worker/folder/browser`); porting it into the clone was not attempted.

## Browser support of JSPI (web, 2026-12-24)

Chrome 137, Edge 137, Firefox 153, Safari 27. Matches the publisher's existing notice.

- https://github.com/web-platform-dx/developer-signals/issues/521
- https://wasm-bindgen.github.io/wasm-bindgen/reference/jspi.html
- https://github.com/mdn/browser-compat-data/pull/30552

## Starter workbook: not possible yet

`📚️examples/🎬️demo/🦀️.rs` defines an `ExampleSource`, but no XLSX app returns it from `examples()`, so the component offers no named example and a site `"example"` would open nothing. Missing: the editor declares its examples, a starter workbook (table, formulas, conditional formatting, chart) as that example's snapshot, a component rebuild, then `"example"` in the site declaration. The shell's `samples` host port is no alternative: it imports `elements/🎁️sample-offer`, which does not exist in live.

## Findings

- The publisher's `publish` script refuses a direct or `repo <script>` call ("Original parent Script process invocation required") and no project target wraps it; `publish.ts` calls the same functions.
- The new test's browser-name check fails on live until the stage lands the boot-screen text.

## Second clone for the final site (rebased tree)

- `site/jobs/clone-2.sh` builds `/Users/ueli/.l/3f08/xlsx-site-2` from `xlsx-next`; `prepare.sh`, `bundle.sh`, `prove.sh` take `SITE_CLONE` and `SITE_OUT`. With `SITE_CLONE` set the proof runs `site-publisher-1224/journey.ts` (open, edit, undo, Save File checked by openpyxl, reload, second visit from cache).
- The no-data-folder fallback is removed from the stage; `xlsx-next` does not carry it. It remains only in `xlsx-site` (the `h` fallback).
- On the clone: config check OK, copy check stages only `stdio-office`, export walk 0 faults, worker carries the packed loader.
- Six modules of the Lowpoly session's landing were missing in live and `xlsx-next` (launch link and hook, byte file import, icon export delivery, shell session, TypeScript zip writer); the coordinator copied five from `~/.lp/src` into `xlsx-next`, I added the zip writer. Live still lacks them.
- Jobs ready, not queued: `site/jobs/03-site2-bundle.sh` and `04-site2-prove.sh` (`COMPONENT=release-6`). `deliver.sh` takes `SITE_OUT`.
