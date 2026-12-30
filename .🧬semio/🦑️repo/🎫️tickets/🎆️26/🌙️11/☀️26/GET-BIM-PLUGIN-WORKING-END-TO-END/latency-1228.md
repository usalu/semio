# ⏱️ Edit latency on build 15 (Demo House, http://127.0.0.1:6346/), 2026-12-28

## In short
- The 3.8 s by which 3D trailed the plan after a drawn wall is mostly the measurement, not the editor. The speed script reads both canvases back on every frame; headless Chrome renders with SwiftShader, so each read of the 3D canvas costs about 90 ms (median here; the script's own report records a maximum of 422 ms). This starves the main thread exactly while 3D still needs two more scene page round trips. The plan counts at its first patch.
- Without the readback the wall is in 3D about 0.1 to 0.4 s after the plan on a real GPU.
- The rest is guest time per command (every pointer move, down and up carries a 1.1 KB command that is decoded in the guest) and queue order.
- Changed in NEXT: scene page fetches now run before the other owed refresh (port of the live tree's fix, which NEXT did not have).

## Method
Own Playwright probe from outside (User Timing `semio.hop.*`, worker messages, long animation frames, timers, DOM revision), 1600x1000. One run per mode, 4 walls, load average 9 to 35 (compiles running). Treat single numbers as samples, not statistics. `SEMIO_RUNTIME_DIAGNOSTICS=1` printed 45 000 console lines in one run and slowed commits to several seconds; it was used only for structure (`bim-run`, patch contents), never for times.

## Where 3D minus plan comes from
ms from `pointerup`; "plan" is the plan's `patch.paint`, "3D" the first frame with the new geometry revision.

| Run | wall 1 plan / 3D | wall 2 | wall 3 | wall 4 | undo |
| --- | --- | --- | --- | --- | --- |
| Metal GPU | 369 / 694 | 555 / 670 | 304 / 625 | 511 / 868 | 281 / 380 |
| SwiftShader | 240 / 831 | 299 / 715 | 2580 / 2986 | 364 / 2870 | 322 / 572 |
| SwiftShader + canvas readback each frame | 346 / 2957 | 160 / 2897 | 173 / 2528 | 480 / 1954 | 861 / 1088 |

The third row reproduces the reported shape (about 2.5 s extra after a wall, 0.2 s after an undo). Readbacks over 30 ms: 3D 133 times, median 87 ms, max 184 ms; plan 56 times, median 69 ms. Undo differs because it is one command and the 3D change arrives with the first refresh; a drawn wall needs a new mesh, which arrives in a later scene page.

The two slow walls of the second row were not examined; the load was 22 to 35.

## Timeline of one wall commit (Metal GPU, wall 4, plan click = move + down + up)
| ms from release | What runs | Waits on |
| --- | --- | --- |
| 1 to 140 | `canvasPointerMove` command: 27 + 11 + 98 ms of guest turns | guest |
| 141 to 155 | partial refresh | |
| 155 to 260 | `canvasPointerDown` command (this commits the wall): 44 + 12 + 28 ms | guest |
| 267 | refresh of down's result starts | |
| 276 to 376 | `canvasPointerUp` command (changes nothing for this tool) is ahead of the refresh's renders: 62 + 12 + 13 + 34 ms | guest serial queue |
| 436 to 480 | 4 window renders | |
| 482 to 535 | patches installed and painted: **wall visible in the plan** | |
| 548 | full refresh (second of this commit) and `analyseModel` (delay 0) start together | |
| 561 to 737 | analysis command holds the guest; the refresh's renders wait | guest serial queue |
| 738 to 770 | patches | |
| 788 to 834 | owed partial refresh of plan, section, schedule (no patch) | refresh lane, first in first out |
| 835 to 848 | scene page 1 for the 3D window | behind the refresh above |
| 855 | new mesh decoded | |
| 857 to 873 | scene page 2; **wall visible in 3D** at 868 | |

With SwiftShader every 3D frame adds 130 to 700 ms of long animation frame without script time, between mesh decode and the visible revision.

## Timeline of one plan hover
| ms from move | What runs |
| --- | --- |
| 0 to 10 | event to encoded command |
| 10 to 30 | command page, 1126 bytes, guest 19 ms |
| 30 to 39 | continuation, 9 ms |
| 39 to 112 | continuation with 8 polls, 73 ms |
| 114 to 121 | partial refresh, no patch when nothing is under the pointer |

The model is tiny; this is command decode and protocol work, most of the bytes being the view state (see `edit-turns-1223.md`, about 100 µs per byte). A 3D hover sends nothing to the guest (picking is in the page), hence 3 ms. The wall preview (182 ms) is the same path.

Not a cause in these traces: debounces, idle callbacks or retry sleeps. The only timer seen was a 1.6 s one that nothing waits on.

## Change (in `~/.sbct/next`, TypeScript)
NEXT holds the Dec 22 version of the refresh lane. The live tree has had `41-continuations-first` (CAD ticket) since Dec 26; build 15 and the site tree do not. Ported, without the live-only `published()` input-order feature:

- `🛠️ShellHelpers/🔄️ui-refresh/🟦️.ts`: a `first` slot for publication continuations, at most 8 in a row, and a screen turn before the other owed follow-up.
- `🛠️ShellHelpers/🌳️tree-windows/🟦️.tsx`, `🏛️ShellHost/🧩️shell-core-state/🟦️.ts`, `🏛️ShellHost/🔁️contributions-refresh/🟦️.ts`: scene page requests are marked `first`.
- Laws: `🧪️tests/🔁️refresh-coalescing` (two), `🛠️ShellHelpers/🧪️tests/🪟️tree-windows` (one). All three were red before the source change and pass after it.

Expected gain: about 50 ms of 3D after a wall here (the 788 to 834 step), more where a model needs more pages. The CAD ticket measured 0 ms on rested clicks and about 200 ms on fast ones. **Not measured for BIM.** `go16` had already synced the tree when this was written, so it reaches the page with the next sync.

Test result: 159 of 163 in the four files that ran. The 4 failures (canvas clearance, attach card, two picker cases) are identical before the change; they come from my scratch clone resolving two Reacts. `tsc` on the changed files reports no error in them (the whole project ran out of memory; `🧩️shell-core-state` was checked only as an import of `contributions-refresh`).

## Next causes, not changed
1. The measuring script: run it with `--use-angle=metal`, or read canvases only until the first change and take 3D from the revision attribute. Without this its 3D and frame figures describe SwiftShader.
2. Guest decode of the view state on every pointer command (about 100 ms per move, three per click). Rust, framework; patches already sketched in `edit-turns-1223.md`.
3. `analyseModel` competes with the windows' renders (100 to 200 ms in 3D). The shell cannot tell it from a follow-up a gesture depends on; the guest has to mark background follow-ups, then the shell can start them after the windows are complete.
4. The no-op `canvasPointerUp` is queued ahead of the renders of the commit (about 100 ms to the first paint).
5. Two full refreshes per commit.
6. All scene pages in one render (`40-all-asked-segments`, CAD ticket; not in live either).

## Also seen
- NEXT's `🎭️modes/✏️edit` world body (`✏️editor/🖥️play-app/🦀️.rs`) prints `TRIAGE cam …` on every 3D render. It is someone's debug line and should not ship.
- Many TypeScript files under `📺️renderer/🧑‍🎨engine/🧱️elements` are older in NEXT than in the live tree. Whether other live fixes are missing from the site was not checked.

## Not verified
No browser measurement of the change (the coordinator builds). House and office not measured. Drag commit not traced. No third-party oracle for the lane order law.

Probe and logs (temporary, not in the repository): `/private/tmp/claude-501/s/739096268704/scratchpad/lat/`.

# Second round (same day, coordinator's follow-up)

## Correction to the first round
"Mostly view state to decode" for the 100 ms of a plan pointer command was taken from an older document, not measured. The measured part is the size: a `canvasPointerMove` page is 1125 bytes, 405 command and 714 view, and the view bytes are identical from move to move.

## Baseline on build 16 (port 6347, without any change below)
`bim-editor-speed.ts` with `--gpu on` (new), Metal, load 10 to 15 (builds running, not a quiet machine). Median ms; n in brackets.

| | Demo House | Family House | Office Building |
| --- | --- | --- | --- |
| plan / 3D usable after open | 3.8 / 4.6 s | 10.3 / 16.6 s | 5.0 / 8.6 s |
| draw wall, plan | 300 (8) | 272 (6) | 341 (6) |
| draw wall, 3D | 1273 (7) | 4736 (6) | 2167 (6) |
| drag commit plan / 3D (1) | 178 / 364 | 1025 / 3404 | 375 / 1289 |
| undo plan / 3D (4) | 274 / 389 | 1089 / 1329 | 608 / 1000 |
| plan hover | 145 | 144 | 144 |
| 3D hover | 3 | 5 | 8 |
| wall preview | 134 (1) | 76 (3) | 167 (4) |
| drag preview | 102 | 168 | 161 |
| pan, zoom, orbit frame | 16.7 | 16.7 | 16.7 |

The old script reported 100 to 150 ms frames for pan, zoom and orbit and 4.7 s for a Demo House wall in 3D. Those described SwiftShader and the readback. Failing on all three models, not examined: `switchStorey` (the plan never changes) and the property step (a 30 s wait times out); Demo House also offers no schedule `Show`. With the script change the house and office runs finish in about 2 minutes (before: stopped after 7).

## Family House: why 3D is 4.5 s behind the plan
Traced on 6347 (two walls, GPU). After the commit there are two full refreshes (about 0.9 s and 2.2 s). `analyseModel` is dispatched with delay 0 beside the second one, and the continuation of that command is one guest turn of 2154 ms (7 polls). The window renders of the second refresh queue behind it, and the new mesh arrives only after them.

## Causes found and changed (all in `~/.sbct/next` unless said)

1. **The decoded view cache was not wired.** `arm_view_cache`, `probe_view_cache` and `share_view_with_cache` had no caller (the compiler warned "never used" in the ticket's own check logs), so every pointer command decoded, bound and retired the whole view. The wiring was written on Dec 11 (FEM, `fem-2d-click-and-view-cache-2026-12-11.md`) and overwritten about 15 hours later by an older copy of `custody/🛂️manifest/🦀️.rs`. Restored the three hunks, taken verbatim from the replica's kept version. **The live tree has the same gap.** The FEM law for it (`hub/fem/🧪️tests/🔬️page-ingress`) is not mounted in any crate, in NEXT or live.
   - **No law yet.** A hub-workspace law was written and removed again: the coordinator ended its build (50 minutes under the shared lock, disk down to 11 GB) before it ran. It belongs in the model workspace (`…-editor-tests`, a command page through `poll_kernel_owned`: n moves, one decode; a changed view decoded anew). In that build `semio-plugin-runtime-ops` compiled with the wiring and its dependents went on compiling.
2. **The no-op release.** The host already drops an unmoved release when the guest publishes `releaseAfterMove`; no BIM window did. The meta record now says so for the 47 utilities that act on the press (`PRESS_ONLY` in the editor kit). Law in the gestures tests (not compiled or run): for each of them, press and release equals press alone, over three clicks. Select, move, rotate, copy, mirror, arrays, areas, points, site tools, underlays, viewports, structure loads and paste keep their release.
3. **Moves** were already coalesced: the lane has one send in flight and merges everything offered meanwhile into one owed batch (existing gesture lane laws). Nothing changed.
4. **Follow-ups wait for the windows.** A program's own `dispatchAction` (analysis among them) now starts once the refresh lane has applied everything owed, the scene pages those led to included, and at the latest after 1500 ms (`uiRefreshSettlingV1`, `UI_FOLLOW_UP_WAIT_BOUND_MS`). An edit in between joins the lane, so the wait covers it; the bound counts from when the follow-up was due. No special case for a panel that waits for the analysis: it starts as soon as the pictures are applied. Analysis progress is unchanged.
   - This applies to every program's follow-up, not only BIM's analysis: the shell cannot tell them apart.
5. **Debug output.** Removed `TRIAGE cam` (3D render) and `TRIAGE sweep` (every sweep press). Other `eprintln!` in the BIM paths are behind the runtime diagnostics switch or in tools and tests; the TypeScript `console` calls on the editor's paths are fault reports or diagnostics.
6. **Speed script** (ticket folder, edited in place): `--gpu on` by default, and with more than one window watched a canvas is read only once a patch was installed (3D: once the geometry revision moved). Its tests: 7 pass.

## Expected, not measured (no build from these changes yet)
- A plan pointer command: most of the view's share of about 100 ms goes; how much is left is for build 17 to show. The Dec 11 native figure was 15 600 to 1 200 retained items per command.
- A wall click: one command less before the paint (the release, about 100 ms of guest time on Demo House).
- Family House 3D after a wall: the 2.1 s analysis turn moves behind the windows, so about 3.5 s becomes about 1.4 s in the traced run.

## Still open, seen and not changed
- The analysis holds the guest for 2.1 s in one turn on Family House. It now runs after the pictures, but a pointer move during it still waits: the step has to be sliced (BIM inference, Rust).
- Two full refreshes per commit (0.9 and 2.2 s on Family House).
- Scene pages one refresh each (`40-all-asked-segments`).

At 21:40 the native test batches of this machine were refused for disk space (11.2 GiB free, 13.5 needed).
