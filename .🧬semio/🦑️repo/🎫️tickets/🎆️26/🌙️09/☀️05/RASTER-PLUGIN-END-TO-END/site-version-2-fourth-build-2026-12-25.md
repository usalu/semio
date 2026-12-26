# Version 2, component of 00:12 (freeze 23:57): speed and limits (2026-12-25, 00:46–01:05)

Page: `site-p189` on 6189, new component with the page bundle of 6179. Separate headless test browser, fresh storage per case, images generated in the page, DWG not compiling. `profile/time-imports.ts`.

## Import

| Image | Before | Now |
| --- | ---: | ---: |
| 500×500 PNG | about 26 s | 1.4 to 1.9 s |
| 1000×1000 JPEG | 80 to 100 s | 2.5 to 3.2 s |
| 1000×1000 PNG | not measured | 3.7 s |
| 1800×1800 JPEG | not measured | 6.4 s |
| 3000×2000 JPEG | over 5 minutes, then a crash at 2 MiB | 11.0 s |
| 3000×2000 PNG | not measured | 23.8 s |
| 4000×3000 JPEG (scaled to 4 MP) | not possible | 13.4 s |
| 4000×3000 PNG | not possible | **plugin dies after 10.5 s**: `OwnershipLimit: step demand exceeds what the finite stock can ever supply` |

"Now" ends when the layer exists. Drawing takes a few more seconds (about 8 s at 4 MP in the built-in browser).

## Reopening

| Image in the document | Result |
| --- | --- |
| 500×500 | back after 15.7 s |
| 1000×1000 | back after 64.3 s |
| 1800×1800, 2300×1800, 4000×3000 scaled | **not restored**: `command ingress exceeds 2048 pages` (32 MiB) seen at 4 MP; the other two not read in full |

Profile of a reload at 1000×1000: 72 % in `RetainedPersistedDocumentHydration::step_native_mutation`.

## Strokes

Profile of six strokes in 15 s: the plugin is idle for 82 % of the time, about 0.4 s of computing per stroke (canvas not drawn in the headless browser).

## Next component (freeze 01:17), page 6190, 01:49–02:01

| Image | Import | Reopening |
| --- | ---: | ---: |
| 500×500 PNG | 1.9 s | 12.2 s |
| 1000×1000 JPEG | 2.3 s | 54.0 s |
| 1800×1800 JPEG | 5.8 to 7.3 s | old page: refused at 2,048 pages; page limit raised by hand to 5,400: restored after 151.9 s |
| 3000×2000 JPEG | 9.6 s | old page: refused at 2,048 pages |
| 4000×3000 JPEG (scaled to 4 MP) | 12.3 s | old page: refused at 2,048 pages |

Cause of the slow reopening: hydration calls `step_batched`, raster's cursor (`converted`) forwards it to `OriginalOperationReceiving`, which has no `step_batched`, so the trait default does one single step. Profile: 71.5 % in `step_native_mutation`, 32.8 % in the cursor's `step`.

## Component of 02:14–02:33 (freeze 02:03), page 6192, 02:35–02:45

Page limit raised by hand and clock shortcut put in by hand (test page only).

| Image | Import | Reopening |
| --- | ---: | --- |
| 128×128 PNG | 0.4 s | **fails after 62 s** |
| 500×500 PNG | 1.1 s | **fails after 62 s** |
| 1000×1000 JPEG | 1.9 s | **fails after 62 s** |
| 1800×1800 JPEG | 5.4 s | **fails after 64 s** |
| 4000×3000 JPEG (scaled to 4 MP) | 11.0 s | **fails after 65 s** |

Regression from `operation-receiving-batched-on-l2n.patch`: `batch` asks for the binding's depth + 2, the scope lends depth + 1, so no step is ever made (`native fold turn made no step … depth 2`). Fixed in the 02:46 freeze (+1, and fallback to a single step), not built yet. No component before that fix may be published.

## Page bundle

Not admitted since 00:45. In a quiet window from 02:47 to 02:57 with no work of ours or of the DWG session, 2,929 MB were still missing. Held by fseventsd 3.8 GB, the fleet service 3.8 GB (17 processes), the Claude app 5.6 GB (70 processes).
