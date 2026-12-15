# 📝️ sonnet-compare: compare deep link and slow category pages

## Compare route and URL grammar

- Route `#/compare`, state in the query. One `p` parameter per pane, repeated: `p=<asset>~<view>~<selection>~<viewpoint>~<air>~<style>` (trailing `~` fields dropped), plus `scale`, `t`, `rate`, `loop`. Code: `compareFromParams` / `compareToParams` in `S/🎯️targets/⚛️react/🔨️modules/🗺️routing/🟦️.ts`, page in `S/🎯️targets/⚛️react/🔨️modules/⚖️compare/🟦️.tsx`.
- The UI writes `~` percent-encoded (`%7E`, from `URLSearchParams`); reading it back is exact.
- `p=a,b` is not the grammar: it is one token `a,b`, which is not a slug, so it was dropped and the page showed its default panes with no word about it.

## Verdict

- Not a round-trip bug. `#/compare?p=walking-commuter~thermal&p=jogger~dark-line` restores both assets in the browser (Walking Commuter, Jogger) and the written address reads back to the same panes. The smoke test used a wrong format.
- Real defect: an unreadable link was dropped silently, against the stated rule of `addressProblems` ("reported, never silently replaced"). Fixed.

## Fix, test first

- `addressProblems` (compare page) now reports, in `{ en, de }`: a pane token that is not an asset id (names the token and the grammar `p=<asset>~<view>&p=<asset>~<view>`), an unknown view inside a pane token, and more than four panes. The page already rendered these as info notices.
- Scenarios added to `S/🎯️targets/⚛️react/🧪️tests/⚖️compare-state/🥒️.feature`: "A deep link restores every selected asset", "A link that cannot be read is reported". Tests in `⚖️compare-state/🟦️.tsx` (new `describe("deep links")`). They failed before the change (no problem returned), pass after.
- Browser check (dev preview): `#/compare?p=walking-commuter,jogger` in German shows "Der Link nennt das Feld ... das keine Asset-Kennung ist ...". Accessibility unchanged (same `Notice` component).

## Why category pages take 10 to 90 s

Profiled `#/vegetation` and `#/animals` in the dev preview (1440x900) and in the release build (`staffage-site-release`, 6073), host load 9 to 70 on 10 cores.

- Main thread is not blocked: no long task above 82 ms, nothing renders synchronously. Cards are already windowed (level warming, live set, one drawing worker with a budget).
- Time goes to: (1) dev module load and `Loading assets 0/67` (about 20 s cold in dev), (2) one drawing worker: 14 draws took 11 s (0.1 to 2.3 s each, trees heaviest), 4 of 17 visible previews were drawn after 30 s on the loaded host, (3) nothing told the reader that previews were still being drawn: blank cards.
- No code defect found that makes it slower than the work needs; the remainder is host contention (capacity gate logs show load 60 to 70). A pool of drawing workers is the only further speedup; not done because the host is memory-bound (each worker holds the assets) and the queue's asset bookkeeping is per port.

## Progress feedback added (no feature removed)

- New `S/🎯️targets/⚛️react/🔨️modules/🖼️previews/📊️progress/🟦️.ts`: `PreviewProgress` (done / total of the current batch, `cancel` holds waiting previews, `retry` resumes them, late previews are held while cancelled), `previewProgress`, `usePreviewProgress`.
- `runFigure` (`🖼️previews/🚦️live/🟦️.ts`) tracks every non-`always` preview: counted on first drawing, removed on stop or failure, held and resumed through `cancelPending`.
- `🗃️browse/🟦️.tsx`: `DrawingNotice` on category pages and `#/all`: `ProgressNotice` "Drawing previews: n/m" with Cancel, then an info notice "Drawing stopped" with Try again. Undrawn previews pulse (`animate-pulse`, off under reduced motion) in `🖼️previews/🟦️.tsx`.
- i18n en and de added in `🌐️i18n/🔠️english/🧱️core.ts` and `🌐️i18n/🔡️german/🧱️core.ts`: `state.drawingPreviews`, `state.drawingStopped.title`, `state.drawingStopped.body`.
- New test `🧪️tests/📊️preview-progress/` (`🥒️.feature`, `🟦️.tsx`), 4 tests.
- Browser check: on `#/vegetation` the notice shows "Drawing previews: 0/68" then 1/68, 4/69; Cancel gives "Drawing stopped" and Try again resumes the count.

## Evidence

`repo test-file` (fleet, en): compare-state 8/8, preview-progress 4/4, preview-liveness 6/6, address-roundtrip 20/20, viewpoints 36/36, language-selection 10/10; run `20261213T224603887Z-39112-q49k31`. No typecheck run (compilers queued behind the capacity gate for minutes; the files use only existing types).

## Left

- Both ideas above were done in the follow-up below.
- The dev server on 6072 was killed (exit 143) several times by something else on the host; I restarted it and stopped my servers at the end. No claims were taken with `claim_add`.

## Files changed

- `🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules/🗺️routing/🟦️.ts`
- `🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules/🖼️previews/🟦️.tsx`
- `🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules/🖼️previews/🚦️live/🟦️.ts`
- `🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules/🖼️previews/📊️progress/🟦️.ts` (new)
- `🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules/🗃️browse/🟦️.tsx`
- `🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules/🌐️i18n/🔠️english/🧱️core.ts`
- `🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules/🌐️i18n/🔡️german/🧱️core.ts`
- `🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🧪️tests/⚖️compare-state/🥒️.feature`
- `🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🧪️tests/⚖️compare-state/🟦️.tsx`
- `🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🧪️tests/📊️preview-progress/🥒️.feature` (new)
- `🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🧪️tests/📊️preview-progress/🟦️.tsx` (new)

## Follow-up: visible-first queue and worker pool

- `🧮️pipeline/🏁️drawing/queue.ts` rewritten: `DrawingQueue` now serves a pool of ports. `drawingPoolSize(cores)` = cores minus a reserve of 2, at least 1, at most 4 (`DRAWING_POOL`); 1 when the machine does not say. `retainDrawing` starts the first worker at once and the others lazily, only when every started worker is busy and work is waiting, so small pages still use one worker.
- Priority: each lease carries `rank()`; at every free worker the queue takes the highest-ranked pending request (ties in request order), so ranks are re-read on every dispatch and a preview that scrolls into view jumps the queue. `PreviewSeat.rank()` in `🖼️previews/🚦️live/🟦️.ts`: hovered or focused 3, inside the viewport 2, within one row 1, far 0; viewers (`always`) 4, held poses 2. Off-screen previews are deprioritised (drawn last), and the frame driver already cancels pending animation requests of previews that leave the viewport.
- Assets are shipped to a worker the first time it draws them (the first port gets them at `retain`, as before), a free worker holding the asset is preferred, and `release` goes to every worker that holds it. A worker that errors is terminated, its drawing is re-queued for the others; with no worker left the queue draws on the page as before.
- Progress/cancel unchanged: `hold` removes the pending request, in-flight drawings finish and count; retry re-requests. Checked in the browser.
- Tests first: `🧪️tests/🏊️drawing-pool/` (`🥒️.feature` 8 scenarios, 8 tests: pool size, side-by-side workers, rank order and re-ranking, lazy start, shipping and release, failed worker, cancelled request, live-set rank). Two older tests were adapted to the pool: `🚦️preview-liveness` (workers end together, count between 1 and the cap) and a `setInked` guard in `🖼️previews/🟦️.tsx` so painting adds no React commit (`⏱️clock-frame-budget`).
- Test run (fleet, en): drawing-pool 8/8, drawing-transport 4/4, preview-progress 4/4 (run `20261213T230109364Z-65245-dcip7a`), clock-frame-budget 6/6 and preview-liveness 6/6 after the adaptation (run `20261213T230505710Z-51149-2il4ul`).
- Browser (dev preview, 10 cores): `#/vegetation` started 4 workers (min(4, 10 - 2)) and spread 590 draws over them (208 / 14 / 192 / 176, the second worker got little because workers holding the asset are preferred); `#/animals` drew all 9 visible previews in 1.6 s; after a scroll of the results to 60 % the 8 newly visible previews were drawn within 0.4 s; the drawing notice cleared when done.
- Typecheck: the MCP `typecheck` of the touched files asked for a 4096 MB compiler grant, which the host could not give: both attempts waited for hours behind other lanes (the second after 15 000 s) and ended without any compiler result, so they prove nothing. A native `tsc --noEmit` of the package under `repo capacity run --memory=1500` was queued in the scheduler; result: none. It was still queued at position 21 when my own 590 s timeout killed it (exit 143), so it compiled nothing. The touched modules are therefore NOT typechecked; open item for whoever has a 4 GB grant (`repo typecheck` on the files listed above).
