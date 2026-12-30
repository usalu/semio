# 🏁️ Production pass 2026-12-28

Starting point: the published build of 2026-12-25 (`production-readiness.md`), used by hand at 1440x900 and 375x812.

| # | Finding | Severity | State |
| --- | --- | --- | --- |
| 1 | Reload with a saved document sometimes ends in "could not be opened completely"; "Try again" works | critical | fixed, journeys 3, 7, 12 |
| 2 | Line drawings are black on a nearly black preview in the dark theme; no page edge, zoom or pan | high | fixed, journey 15 |
| 3 | Viewer shows the model as a speck and has no drawing window | high | fixed, journey 11 |
| 4 | Editor to Viewer to Editor: red "interactive-job.stale" notice, orbit and panels lost | high | fixed, journey 11 |
| 5 | Models with the CAD default material (pure black) are unreadable in the 3D view | high | fixed; checked by its unit tests, no journey of its own |
| 6 | No DXF export | high | fixed, journey 15; not opened in a CAD program |
| 7 | No paper sizes | medium | fixed, journey 15 |
| 8 | "Use current view" exports the whole model from a zoomed parallel view | medium | fixed, journey 13 |
| 9 | A reload can change an orbit slightly | medium | fixed, journey 14 |
| 10 | Internal commands in the menus, Actions menu longer than the screen, drawing window named "Icon" | medium | fixed; seen by hand on the published version on 2026-12-29 |
| 11 | "Live camera" numbers do not match the fitted picture; raw floats | medium | inspector shows tidy values and a hint while the framing is automatic (seen by hand); a view reopened at another window size still differs, see below |
| 12 | Catalogue rows flash away, Window Options cut off "Camera views", status bar shifts the layout and is three rows high on phones | medium | fixed; seen by hand at 1440x900 and 375x812 |
| 13 | Native Rust tests did not compile on the live tree | high | the tests compile and run; 24 editor tests failed in the first run, being fixed |

Journeys 2 to 4 failed on the old build only because the script reads menu labels from the live manifest, which was renamed after that build.

## Browser pass on the refreshed build (2026-12-29)

Found by running the new bundle, not by unit tests.

| Defect | Cause | State |
| --- | --- | --- |
| Documents not saved, editing paused | the shooting site did not declare `staticLocalStorage` | fixed, seen in the browser |
| Plugin dies on every start, load bar never ends | thumbnail request → `photos:out` cannot rasterize in the browser → the refusal was fatal | thumbnail now taken from the drawing on screen (`IconRenderHost/drawn-picture`, 7 tests); framework answers a refusal as an ordinary fault (compiled, test not yet run) |
| About 5 s lost at start, first keys ignored | two calm waits for one instance reset each other | fixed (`createCalmAfterLoadV1`, 22 tests), see `start-calm-wait.md` |
| Zoom buttons hidden by the window tab, then by the inspector | placed in occupied corners | bottom centre, seen in the browser; at 1440 px the open inspector still covers its last button |
| Page error `unwritten?.status is not a function` | build copy mixed two states of the shell | copy refreshed, journeys pass |
| Build tool reuses an old component although sources changed | reused units record no source list | entry set aside; permanent fix in the live tree, not yet proven by a release build |

Later the same day all 17 journeys passed on the bundle of 07:44 (`production-readiness.md`).

## Look by hand on the published version (2026-12-29, 09:00)

| Finding | State |
| --- | --- |
| A view kept at one window size and reopened at another was not fitted again: the shot frame and the drawing differed | fixed, seen in the browser (`return-visit-probe.mjs`) |
| A phone in landscape (812x375) got the two-window desktop layout, the drawing was shown at 2 % | fixed, seen in the browser; the movable Search button still covers a part of the drawing there |
| `World3dHost/🧪️tests/🔲️shot-frame` tested two functions another worker's version of the source no longer had | merged into one module, 46 tests |
| Every start said "The drawing is still opening. Please do that again in a moment." and lost the report of the model's layers and box | the report waits for the end of the opening (`waitingReports`); journey 1 now checks for the notice |
| That fix alone made 3 of 23 runs of journey 16 show the new example's name over the old model: the example was chosen while the program answered the report | a chosen document waits for a running report (`occupy`); 24 of 24 runs under load pass |

A first start at 375x812, and resizing while the page is open, give the right frame.
