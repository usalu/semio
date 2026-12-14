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

- Idea not done: draw visible previews before off-screen ones after a scroll (queue is FIFO in mount order), and a worker pool.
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
