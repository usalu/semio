# 🎥️ Shooting: state of the published version (2026-12-29, 10:20)

Published to `~/Documents/3d-to-2d.semio-tech.com` (component of 06:26, bundled 10:03, published 10:15). Committing and pushing that folder is up to its owner. The build procedure is in `site-release.md`, the findings behind this version in `production-pass-2026-12-28.md`.

## Browser journeys

All 17 passed one after the other on one bundle, in Chromium on the graphics card of a Mac (`sh T/site-journey.sh <folder> <number>`).

| Journey | Covers |
| --- | --- |
| 1, 2, 9 | cold load and warm reload, no notice at a start nobody touched, example with live drawing, browser without JSPI |
| 3, 7 | import of GLB, glTF, OBJ, STL, PLY, 20 MB and a damaged file; reload keeps a 20 MB model |
| 4, 5, 6 | every change redraws; SVG, PNG, PDF, ZIP and copy; undo, redo, delete, duplicate, reorder |
| 8 | German and English, 390 px touch, keyboard, accessible names |
| 10, 13, 14 | select and transform, "use current view", exact 3D view after a reload |
| 11 | editor to viewer and back |
| 12 | eight reloads on a slowed processor |
| 15 | paper sizes, dashed hidden lines, DXF, preview zoom |
| 16 | every example, on a first and on a returning visit |
| 17 | document library: new, listed with picture, reopened |

On the published folder itself 1, 5, 8, 16 and 17 passed. Journey 16 also passed 24 times in a row under load, because a rare failure had been found in it (`production-pass-2026-12-28.md`). `return-visit-probe.mjs` reopens the site at desktop, phone upright and phone sideways.

Checked by separate probes on the version of 07:20 (changed since: the line clean-up, reopening at another window size, the layout of short windows, the reports during opening): "Export Document", "Save as file", "Import Document…" and "Open file…" each give back the same drawing with its model in a fresh browser (`archive-probe.mjs`, download and upload path; the browser's own file dialogs were not driven). On the bundle before publishing: "Export Document" after switching the example on a returning visit (`export-document-probe.mjs`). First keys after the start: `input-ready.mjs`.

## Speed (graphics card, local server)

Cold load 1.2 s, most changes 0.4 to 0.8 s, section cut 1.1 s, 20 MB import 4.0 s, second example 1.7 s. Without a graphics card the first drawing takes 9 to 14 s.

## Native tests

| Package | Result |
| --- | --- |
| Shooting editor | 114 of 114 passed (2026-12-29, 11:49, 138 s) |
| Page presentation beside an open receiving, at the release stock of each host | passed |
| Refused media export is reported and the instance answers afterwards (`semio-plugin-tests-11-2`) | 1 of 1 passed |
| Shooting configuration | 2 of 2 passed (test program of 2026-12-28 22:37; no Rust source of the package changed since) |
| Shooting inferences | 5 of 5 passed (test program of 2026-12-28 22:36; unchanged since) |
| Shooting schema (document and viewer) | 9 of 9 passed (test program of 2026-12-28 22:38; unchanged since) |
| Shooting `mut-any`, `mut-any-2` | no tests in the test program |

The editor run used the test program compiled at 10:35, in a copy of which the one number of the embedded fixture `🎟️caller.json` was set to the corrected value (`native-release-stock.md`). A regular build with the corrected fixture has still to repeat it.

## Known gaps

| Gap | State |
| --- | --- |
| Native Rust tests of the shooting editor | see "Native tests"; the Load-history and reopen tests of the framework have not run yet; work stopped at 12:50, see `handover-2026-12-29.md` |
| "Download backup" in the recovery screens | changed, covered by unit tests only |
| DXF | structure and entity count read; no CAD program opened it in this round |
| Phone held sideways | the movable Search button covers a part of the drawing |
| "Copy drawing" shares its icon with another command | fixed in the source, needs the next component build |


## Installed build at 14:02 UTC

The local Pages checkout holds 1,515 verified files and 173,345,896 bytes. It includes the mobile Search reserve and the corrected DXF table handles and ownership. The checkout is available for its owner to commit and push. Its prior Git HEAD, CNAME, and README were verified after placement.

- All 18 Chromium journeys passed against the accepted bytes. The drawing host and Search controls remain disjoint in portrait and landscape, including with Search open.
- WebKit passed the real Forest GLB picker, canvas and drawing updates, and SVG export.
- Chromium reopened the same decoded drawing through Import Document and two Open file routes using the files produced by the real archive and local document exporters.
- ezdxf read the actual 324,938-byte export with 2,102 LINE entities, zero audit errors and zero repairs.
- Stock Firefox rendered the default drawing. Full Firefox import coverage remains pending. In stock headless automation both attached and detached native pickers cancelled in a minimal standalone page, and the managed Firefox binary failed before application load while opening its profile.
- The installed optimized component is the one used in the earlier release. The compiled clipboard glyph and refreshed source receipt depend on the final Wasm link.

The run IDs and integrity checks are recorded in [the active release record](../../../🌙️07/☀️23/GET-SHOOTING-WORKING-END-TO-END/📝️native-site-active-build.md). The measured timings above refer to the earlier local release and test environment.


## Current verified Pages release at 15:04 UTC

The checkout holds the refreshed 1,515-file, 173,345,924-byte release, including the newly linked clipboard glyph. Its package receipt, optimized Wasm, Git status and separate physical Chromium startup and mobile smoke were verified. The accepted bytes passed all 18 Chromium journeys, the WebKit picker and export, Firefox DOM-drop import and export, the independent DXF audit, and byte-exact Chromium Bridge recovery. The checkout is ready for its owner to commit and push. The [release handoff](../../../🌙️07/☀️23/GET-SHOOTING-WORKING-END-TO-END/production-release.md) records current scope and remaining test boundaries.


## Current verified Pages release at 16:10 UTC

The checkout now holds receipt `59aa7f7be7e5d336b5c1509e097d3b08180ca6b65e2af4e3069d27f7a7729802`, with 1,515 checked files and 173,346,449 bytes. The latest transaction updated three entry pages. The app’s detailed startup notice now takes over from the earlier generic progress card as soon as the program download begins. The strict throttled check passed on the installed Pages working tree. Explicit cancel and in-app retry, all 18 Chromium journeys, WebKit and stock Firefox import, two exact backup recovery modes and an independent fresh DXF audit passed on the shipped bytes. Physical startup and mobile Search smoke also passed. Local checkout evidence and remaining native framework verification are in the [release handoff](../../../🌙️07/☀️23/GET-SHOOTING-WORKING-END-TO-END/production-release.md).
