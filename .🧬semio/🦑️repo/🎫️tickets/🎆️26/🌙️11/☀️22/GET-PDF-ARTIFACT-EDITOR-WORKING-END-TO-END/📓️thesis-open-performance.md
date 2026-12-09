# Thesis open performance (1550 pages, PDF 1.7 editor, wasm `stdio-pdf`)

Host: own dev host on 6285 (stopped, data/vite dirs under `.cache/b/p/m/pdf-host-6285` deleted), Chromium headless shell via `journey-kit.ts`, load average 7-8 on 10 cores (other agents' cargo and sweeps running). Wasm unchanged since 2026-12-04 00:05 (161 MB, no name section, so wasm frames are anonymous).

## Findings

### (2) "First progress sample at 375 s" is a harness artefact, not a blocked main thread
- `sweep-document.ts` kept the last 127 samples (`splice(1, 1)` dropped the oldest non-initial sample once 128 were stored). With a bar changing every second the first retained sample was the one 127 s before the open finished (510 s - 135 s = 375 s). The stall band itself shows after `stallBoundMs` = 5 s.
- Direct measurement (`diag-thesis-open.ts`: `longtask` observer plus a 50 ms heartbeat, sampled every 5 s): band `Working: 1,171,825 work units done` present at the 10 s sample, rising ~290 K units/s. Main thread during the page-offering and drain phase: 0 long tasks, 0 heartbeat gaps (5 s windows).
- Sweep with the fixed sampler (r79): `firstBandMs 10003`, `maxMainThreadGapMs 34` over the whole run. No chunking of page offering is needed: offering the 65 command pages takes seconds, and the drain loop already yields per turn (`yieldPluginUiContinuation`).
- Drain-loop accounting (temporary instrumentation, reverted): per 5 s window 470 turns, `submitTurn` 4.9 s (99%), accept 2 ms, backoff sleeps 30-140 ms, ~3 100 fuel per turn, ~10.5 ms per turn. The renderer is not the bottleneck of the open.

### (1) Open time: guest bound, not a renderer regression
- Runs on the same wasm: 540 s (diag), 591 s (profile run), 475 s (sweep r79), 510 s (r78). Earlier 104-124 s opens were on lighter host load and older wasm. The same-wasm spread (475-591 s) and 85% single-core worker usage under load average 8 show host contention; there is no renderer-side time to win back (see accounting above).
- CDP profile of the shard worker (`diag-worker-profile.ts`, 20 s window at 40 s into the open, 95% busy): ~28% of worker time is jco glue for two synchronous host imports, `wasi:clocks/monotonic-clock#now` and `semio:framework/pure#operation-clock-us` (`_trampoline23` / `_trampoline49`: `_lowerImportBackwardsCompat`, `createNewCurrentTask`/`AsyncTask`, `createSubtask`, `_withGlobalCurrentTaskMeta`, `_debugLog` argument arrays, `clocks.js now`). Each clock read creates an AsyncTask; the guest's `should_yield`/deadline checks read the clock per work iteration (`⚛️reactor/🎟️context/🌉️call/🎭️exports/🦀️.rs:184 original_job_clock`). Remaining 70% is anonymous wasm.
- Guest-side recommendation (needs wasm rebuild, NOT done here): read the clock once every N fuel units / steps (e.g. every 256 fuel) instead of per iteration, or hand the guest a pre-computed deadline in fuel. Upper bound of the gain: ~1.4x of the open. Bigger lever: the turn is cut at ~10 ms / ~3 100 fuel by the guest's 7.5 ms step deadline, 113 M units need ~36 000 turns; a larger guest turn would not help clock cost but would cut per-turn fixed cost (origin refresh grant, ack bookkeeping).

### Main thread after the open: React dev profiler vs the hop-trace measure buffer
- CDP main-thread profile 15-45 s after the open (canvas phase): `clearMeasures` = 6.3 s of 31 s (20%), called from React's `logComponentRender` (dev build, Vite). Chromium walks the whole User Timing buffer on every `clearMeasures(name)`; the always-armed hop tracer (`⏱️trace/🟦️.ts`, `performance.measure` per span, never cleared) kept growing that buffer (thousands of `semio.hop.*` entries), so every React commit paid for it. Earlier diag showed the symptom: 1-2 s heartbeat gaps and long tasks of 0.3-1.5 s per 5 s near the end of the open.

### (3) "thesis publishes its Page canvas and first thumbnail" failure: harness bound, not a fault
- The gate waited until `started + 600 s` while the open alone took 475-590 s. After the open the Page canvas (6 732 943-byte scene lane, published in bounded resource pages) advances ~64 KB per UI refresh turn, ~3 s per turn (`thesis-refresh-turn` durations 2 976-3 037 ms, `stop: idle`, 1 patch). In r78 the bar stood at 2 490 368 / 6 732 943 when the bound hit; the evidence listing 65 pages was only the thumbnail rows, the canvas frame had not changed (`544x942:-2135344320`, initial).
- The 3 s per refresh while main thread (75% idle) and shard worker (100% idle in a 30 s profile) are both idle is NOT explained: a constant ~3.0 s wait. No `3000` constant in the renderer plugin runtime, shard client or shard runtime; not a `setTimeout` in the settle path. Suspect the guest's own poll wake (nextWake) or the scene-lane resource page ack cadence. Open follow-up, worth ~180 s of the thesis open-to-ready time.

## Fixes (TS, served live; no Rust change, no wasm rebuild)

1. `🧰️framework/🔨️modules/⏱️trace/🟦️.ts`: new `HOP_TRACE_MEASURE_RETENTION = 256`; `defaultHopTracePorts().measure` clears a span name's User Timing measures once 256 were published. The in-memory ring (`HOP_TRACE_RING_CAPACITY` 20 000, used by laws) is untouched. Measured buffer size over the whole r79 thesis run (open + canvas): max 1 502 at open, 1 761 at canvas ready, bounded.
2. `sweep-document.ts` (large step): progress sampler keeps the first band sample (`splice(2, 1)`), records `firstBandMs`, `maxMainThreadGapMs`, `maxMeasureBuffer` as a header element of `progressHistory`; patch-install cursor is time-based (the measure buffer is now cleared); the Page canvas gate waits progress-aware (until the visible progress values stop changing for 180 s, capped at 3x the transfer bound) instead of a flat 600 s from the start.
3. New diagnostics: `diag-thesis-open.ts` (long tasks, heartbeat gaps, bands every 5 s) and `diag-worker-profile.ts` (CDP profiler on the page and every worker; `PROFILE_AFTER_OPEN=1`, `PROFILE_FROM_S`, `PROFILE_FOR_S`; chromium on port 9333).

## Before / after (same host, same wasm, load average ~8)

| Metric | Before (r78) | After (r79) |
|---|---|---|
| open notice | 510 s | 475 s (within the 475-591 s load spread; no renderer change targets it) |
| first band in evidence | 375 s (artefact) | 10 s (`firstBandMs`) |
| max main-thread gap (1 s ticker) | not recorded (diag: 0.3-1.9 s late in the open) | 34 ms |
| Page canvas + first thumbnail verdict | FAIL at 601 s | PASS at 655 s (180 s after the open) |
| measure buffer | unbounded | max 1 761 entries |

Subsequent steps of `large-en` (edit title, save, reopen) ran in the same r79 run: "thesis title edit saves incrementally ..." PASSED; the step then hit the 1 200 000 ms step deadline of `runSteps` during the later save/reopen phase (a media export poll with `pollAwaitMaxMs` ~3 s was still running at 2.5 MB progress). That step deadline is a separate budget question for the next run.

## Crates needing a wasm rebuild
None for the changes above. For the guest-side clock coalescing recommendation: `semio-plugin-reactor` (`⚛️reactor/🎟️context/🌉️call/🎭️exports`) and everything linking it (the `stdio-pdf` editor component).

## Not verified
`repo test-file` for `⏱️trace` laws was not run (fake-port tracer laws do not go through `defaultHopTracePorts`).

## Follow-up: the "idle 3 s per canvas turn" is guest CPU, not a wait (r80 diagnosis, host 6286)

### Cause
- There is no timer, backoff, poll or grant wait. Traced one canvas refresh with the hop tracer from the page (`diag-canvas-turn.ts`: every `semio.hop.*` measure for 20 s after the open). The worker-side stages `worker.receive`/`worker.guest`/`worker.turn` of the `surface-visible` crossing that carries one page request show `worker.guest` = 2 967-2 996 ms for ONE guest `poll` (`drivePolls 0`, `driveStopped "batched"`); host stages around it are 0-1 ms. Page cadence in the sweep log (`refresh.turn` 3 072-3 685 ms back to back) is that single guest poll.
- Why earlier profiles saw both sides idle: `diag-worker-profile.ts` attaches to every worker target, but the pool has two shard workers and only one of them prints a profile (the other returned none); the one printed hosts no actor in that window. In the r80 profile again: main 88% idle, the printed shard worker 100% idle. The hop tracer's `worker.guest` is the authoritative reading: the actor's worker is busy in wasm.
- What the guest does per page request: `render_view_with_resources` (`✏️editor/🖼️page/🪟️windows/🦀️.rs`) repainted the complete 1550-page scene (`canvas_paint`, a `Vec<Value>` of every layer), serialised it (`scene_for_view`, 6.7 MB), cloned and split it (`split_lanes`), FNV-hashed every 4 MiB segment (`WindowResource::new`) and then published ONE 128 KiB page. 6 732 943 B / 128 KiB = 52 requests x ~3.2 s = ~170 s, i.e. the ~180 s. The 64 KB-per-turn reading was the sampling of the same cadence; the grant is not the limiter (one page per request is by design: the guest picks the first matching request).
- Same shape in save/reopen: `pollMediaExport` awaits (`pollAwaitMaxMs` ~3 s in the r79 run) are guest turns of the same order; consistent with the guest repainting the Page window per poll, but NOT measured separately (needs the new wasm).

### Fix (Rust, guest side; needs the wasm rebuild, not verified end-to-end)
1. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🦀️.rs`: `scene_surface_with_resources` split into `prepare_scene_pages` (split + segment hashing once, `PreparedScenePages`) and `scene_surface_from_pages` (publishes the requested page; refuses pages prepared for another surface or window). `scene_surface_with_resources` is the two composed, so every other caller (BIM) is unchanged. Exported from `semio_plugin`.
2. `✏️s/.../🧱️base/✏️editor/🖼️page/🪟️windows/🦀️.rs`: `render_view_with_resources` keeps ONE retained paged canvas (`PAGED_CANVAS`, scenes of at least 512 KiB) keyed by exact equality of every input: snapshot by value (`PdfSnapshot: PartialEq`), selection, view, viewport, overlay layers, locale and window id. Any edit, undo, reopen, selection, zoom, search, locale or window change misses and replaces it; consecutive page requests of an unchanged canvas skip paint, serialisation, split and hashing and cost one page build. Equality (not a revision) is the key on purpose: provisional and transient sources have no revision.
3. Tests: `🪟️window/🧪️tests/🚚️scene-resources/🦀️.rs` (`prepared_pages_publish_every_requested_page_like_a_fresh_split_and_refuse_foreign_owners`: every page of a >128 KiB lane identical to a fresh split, foreign window and surface refused) and `✏️editor/🖼️page/🧪️tests/🔬️unit/🦀️.rs` (`page_requests_of_an_unchanged_canvas_reuse_the_prepared_pages_and_any_changed_input_replaces_them`: output equals the unmemoized path, reuse on identical inputs, replacement on selection, locale, snapshot and window change, threshold respected).
4. Expected effect (not yet measured, needs wasm): first request ~3 s (paint, once), the other 51 ~tens of ms each (clone-free page build plus a snapshot equality check) => ~170 s -> ~5-10 s.

### Crates needing a wasm rebuild
`semio-plugin` (window), `semio-s-artifact-stdio-pdf-page-editor` and everything linking it: the `stdio-pdf` 1.7 editor component (and the other 1.7 subset editors that call `page::render_windowed`: `a`, `e`, `h`, `x`, `vt`, `ua`). BIM plugins link `semio-plugin` too but behave identically (same split code path, composed).

### Not done / risks
- No wasm was built, so the before/after is not measured on the thesis. Before: 52 requests x ~3.0-3.7 s. The sweep `large-en` step deadline (1 200 000 ms) was therefore not re-run; with ~170 s less in the canvas phase and, if the export polls are the same repaint, less in save/reopen, it should fit; re-run `bun sweep-document.ts large-en` after the wasm rebuild.
- The memo retains one snapshot clone + the 6.7 MB lane per Page window (replaced on the next miss). Two Page windows with different views thrash it (correct, slower). The funded-ownership variant is in `canvas-memo-plan.md`.
- A host-only mitigation does not exist: the host cannot ask for more than one page per render and cannot lower the guest's per-render cost.

### Verification status of the Rust change
The one narrow native test run (`sh native-cargo.sh test -p semio-s-artifact-stdio-pdf-page-editor-tests --lib -- page_requests_of_an_unchanged_canvas --test-threads=1`) sat in the repo build queue for over 70 minutes behind other agents' cargo jobs without starting and was cancelled; the two new tests and the refactor are therefore NOT compiled or run yet. First action next: run that command and `-p semio-plugin -- prepared_pages_publish` (plugin window tests) when the queue is free. Possible compile risk: the page test formats `BuiltNode` with `{:?}`.

### Verification results of the canvas-memo change (run via the repo capacity queue)
- Design review: keyed on value equality of the snapshot kept on purpose. `PdfSnapshot` (1.7) has no revision/digest field; the only revision (`artifact_render_publication_revision`) is the render-operation base revision, absent for provisional/transient sources and not threaded through `MainRender` (7 subset editors + the 1.4 lift, which re-decodes a fresh `Snapshot17` per request, so pointer identity cannot work there either). Equality is O(size) only on hit and exits at the first difference; the snapshot clone happens only on a miss (once per canvas change). Kept as is: exact, no stale canvas for edit/undo/locale/view/selection/window.
- `semio-plugin-window-transient` (crate holding `🪟️window`; note: not `semio-plugin`, where the filter matched 0 tests): 11 passed, 0 failed, including `prepared_pages_publish_every_requested_page_like_a_fresh_split_and_refuse_foreign_owners`.
- `semio-s-artifact-stdio-pdf-page-editor-tests --lib`: 83 passed, 2 failed. The new `page_requests_of_an_unchanged_canvas_reuse_the_prepared_pages_and_any_changed_input_replaces_them` PASSES (no compile errors). The 2 failures are unrelated to the memo (concurrent work of others): `every_binding_a_pdf17_pane_renders_resolves_through_its_own_window` (layout references undeclared window kind `s.stdio.window.snapshot-source` in `s.stdio.pdf@1.7/a#editor`) and `layouts_leave_titles_to_the_localized_window_labels_and_the_canvas_has_a_name` (left 6, right 5 at tests/🔬️unit line 2235).
- `check --target wasm32-wasip2 --profile prototype -p semio-hub-stdio-pdf-1-7-editors-component --lib` (hub manifest): EXIT 0, no errors; this component links the a/e/h/x/vt/ua subset editors.

## Page-editor test fix

Crate `semio-s-artifact-stdio-pdf-page-editor-tests`: 83 pass / 2 fail, now 85 pass / 0 fail.

- `every_binding_a_pdf17_pane_renders_resolves_through_its_own_window`: the product was right, the declaration was duplicated. A 17:50 bulk edit registered `snapshot_source_window_definition` twice in 62 editors; another agent removed the duplicates, and the test passes against the current files with no change here.
- `layouts_leave_titles_to_the_localized_window_labels_and_the_canvas_has_a_name`: the test was stale. `document_layout` now ends in a stack of the snapshot-details and snapshot-source windows (thumbnails, page, text layer, inspector, details, source = 6 windows), so the expected count moved from 5 to 6. Changed only that assertion in `🖼️page/🧪️tests/🔬️unit/🦀️.rs`.
- No product code touched, so the PDF wasm component check was not needed.
- Runs used `repo capacity run --memory=3072` with 2 jobs (6144 MB was never admitted); other agents' mid-edit repo-tool files caused two transient load failures that cleared on retry.
