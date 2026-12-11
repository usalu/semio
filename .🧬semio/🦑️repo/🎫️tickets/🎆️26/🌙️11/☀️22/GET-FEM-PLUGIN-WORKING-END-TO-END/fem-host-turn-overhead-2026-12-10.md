# FEM host turn overhead: where one selection click goes in the browser (2026-12-10)

Probes (inputs, kept): `matrix-v3/lat-click3.mjs` (existing, worker postMessage hook: per turn post time, result time, guest and worker time, drive stop reason), `matrix-v3/lat-click4.mjs` (new: same plus CDP `Profiler` on the main page at 200 us, long-animation-frame script attribution, uiPatches per result, `LAT_APP=2d|3d`). Helpers kept in `🗑️generated/lat/` (`an.mjs` per-turn sums, `prof.mjs`/`tree.mjs` profile summaries; the `.cpuprofile` files were deleted). Headless Chromium, 1600x1000, dev servers (React development build), machine under peer load (boot 36 to 119 s).

## 1. Real time to effect versus the harness

New in-page probe (`installSelProbe` in `matrix-v3/lib.mjs`, context init script): a `MutationObserver` on the inspection tree, armed right before the pointer down, stamps the first time the tree text changed to a selected entity with the page's own clock, together with the capture-phase `pointerdown`/`pointerup` timestamps. `pickAt` now reports `effectMs` = pointerup to shown (the real app time, what a user feels after the click), plus `harnessMs` (old: Playwright `Date.now()` from before `mouse.down` to the end of the `selIds()`+`selection()` poll, each poll being about 16 Playwright round trips because `ensureInsp` asks `isPressed` for 8 side panels) and `downToShownMs`. The strict predicate (`ok()`: id regex, `n>=1`, not summary, differs from the previous selection) still decides pass/fail; only the timing source changed. `sel.click-replace` prints all three numbers.

| run | real (up to shown, in page) | down to shown | harness (old measure) |
| --- | --- | --- | --- |
| 3D, lat-click3, idle-ish machine | 1 158 ms (1 257 - 99) | 1 257 | n/a |
| 3D, lat-click4 profile run | 1 233 / 1 168 ms | 1 253 / 1 332 | n/a |
| 2D `util.direct-click`, matrix under load | 2 175 ms | 2 207 | 3 430 ms (1.25 s harness inflation) |
| 3D `sel.click-replace` B, matrix under load | final run did not boot (server republishing); earlier runs predate the probe fix: harness 1 729 to 2 425 | | |

Verdict: the harness inflates by 0.2 to 1.3 s (round trips and a coarse poll), but the real time is still 1.2 s (3D, quiet) to 2.2 s (2D, loaded): 4 to 7 times the 300 ms budget. The app is genuinely slow; the matrix was not the cause.

## 2. Where the 1.16 s of one 3D click goes

Per-turn log of `lat-click3` (`🗑️generated/lat/base3d.txt`) and `lat-click4` (`p3d.txt`, `prof3d.cpuprofile`):

- 23 host turns between pointer up and the effect (and about 130 more cheap turns afterwards, until 1.55 s).
- Guest time inside the shard worker: 580 to 660 ms. Two turns alone are 238 + 221 ms (first run) or 168 + 123 ms (second): `turn::` with 11 634 and 15 119 copied items, 2.7 MB and 1.2 MB, i.e. the retained pipeline of the pointer command, not scheduling. This is the part the Rust peers are cutting.
- Worker overhead beyond the guest: none. `wrk` equals `guest` on every turn, `queue=0` (the postMessage hop costs under 1 ms; 15 ms once), drive stop reasons are `carried`/`batched`/`idle` (the worker-side more-work drive already pumps silent turns itself, one result carries 15 polls).
- Between turns on the main thread when it is free: 0 to 2 ms from result to next post (MessageChannel yield, no timer clamp). In the idle churn after the effect a full turn pair costs 1.5 to 3 ms wall for 1 to 2 ms of guest time. So the per-turn scheduling cost is NOT the problem; yields do not wait on timers.
- Main thread: 440 to 800 ms of JS in the window, serial with the guest because every result must be installed (patch intake, React `flushSync`, window chrome) before the ack turn can be posted. Long tasks 71 + 163 + 65 ms (run 1) and a 312 ms long-animation-frame (run 2: 217 ms `Worker.onmessage`, 50 ms `shared-border commit`, 31 ms `sync`) block the delivery of results that were ready in the worker (turn `framework.section.measures`: 3 ms of guest, 169 ms wall; `framework.panel.history`: 82 ms guest, 153 ms wall).
- Main thread JS by inclusive time (200 us CPU profile, whole 7 s capture): React render and commit 370 ms (development build: `runWithFiberInDEV`, `warnUnknownProperties`), of which `TreeItem` 43, `World3dHost` 35; UI patch intake `installOwnedUiPatchTurn` 109 (`UiDocumentStore.advance` 89, `#prepare` 47); window chrome `shared-border commit` 82; r3f 99; turn dispatch + command ingress pages 68 (`createActorBytePage` 53 ms self).

Serial budget (3D, quiet): guest about 580 ms + main-thread install about 440 ms + hops and waits about 140 ms = 1.16 s. Only the hops (12 percent) belong to the host turn loop and they are already small.

## 3. Fixes made (TS, live on reload)

1. Harness (`matrix-v3/lib.mjs`, `checks-core.mjs`): in-page selection probe described above; `pickAt` uses it for `lat`, falls back to the poll time when the inspection tree is not mounted. No budget loosened.
2. `🎭️actor/📃️page/🟦️.ts`: `createActorBytePage`/`readActorBytePage` built and read every 4 KiB command-ingress page with 4 096 `BigInt(byte) << BigInt(shift)` operations each (about 0.3 to 0.4 ms warm, up to 53 ms self time cold in the click profile, paid on the main thread before every command page is posted). Now one padded copy and 512 `DataView.getBigUint64`/`setBigUint64` words: 0.09 ms per page warm (3.5 to 4.7 times). Format, validation and the single-allocation law are unchanged (a full page returns the one 4 KiB buffer).

No shard worker source change (nothing to regenerate; `shardWorkerSource()` untouched).

## 4. What is NOT a host-turn problem and what would move the number

- Guest turns (about 50 percent): fewer, cheaper turns for the pointer command (the 11 to 15 k item turns after a click; the 3D click still starts a 2.7 MB retained turn although the unchanged camera write is dropped).
- Main-thread install (about 40 percent): React development build, `TreeItem`/`World3dHost` re-render per patch, window chrome `shared-border` recomputing on every commit (82 ms), per-patch store intake. Overlapping guest and main thread (post the next continuation before installing the patch of the previous result) would cut up to 440 ms but changes the ack ordering contract of `patch-ack`/`surface-visible`; not attempted without a protocol law. A production React build would cut the render part several-fold; the matrix runs against dev servers.
- 2D profile could not be taken (2D boot hung twice during republish); the 2D matrix numbers above stand alone.

## 5. Tests

- `🎭️actor/📃️page` in-source suite via `hto-vitest.config.mjs` (`HTO_SOURCES=<file>`): 4 of 4 pass (shared vectors vs Node Buffer, ownership/one-allocation law, plus the new law: DataView reference words for 11 length classes and a throughput bound of 5 ms per full page).
- Matrix: `run.mjs 3d|2d --only sel.click-replace,util.direct-click` ran with the new probe (outputs under `🗑️generated/hto/`); results above.
- No scheduler change was made (the measurement shows none is warranted), so no scheduler test was added.

NOT READY: the 1.2 to 2.2 s is guest turns plus main-thread patch install, not host turn scheduling; the host-side fix left (overlap of guest and install) needs a protocol decision, TS fixes made here are live.
