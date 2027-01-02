# Picker viewport demand and JPEG preparation

Each successful properties render records one fixed-size bitmap for the fill and stroke rows it projected. The picker replaces queued demand with those rows, coalesces duplicates, and skips already settled rows. Scrolling past queued rows no longer makes them run before the newly visible rows. An in-flight thumbnail may finish and enter the scene catalogue. Picker lookups now borrow the saved asset key and compare it with the exact scene key without flattening the key. Each completed row still arms a scoped properties refresh and the preview job no longer allocates a progress byte buffer on each step.

A scene preparation failure now arms the properties refresh that exposes the localized unavailable state. The mounted integration test uses separate referenced and unused image sources from the shared vector fixtures. It checks exact key matching, progressive display, distinct URI output, and a single job with no extra snapshot acquisition. That native test and the new native visibility fixture have not completed under local capacity. The independent [SQLite oracle](test-picker-projection-oracle-jan01.py) passed all six viewport cases. It covers duplicate rows, window replacement, settled rows, empty windows, and the last supported asset ordinal.

| Check | Evidence |
| --- | --- |
| SQLite viewport oracle | `20270101T080129242Z-79586-eqlgex` |
| Native grammar audit | 22 sources and no new grammar diagnostics in `20270101T080112147Z-56850-e47w6f` |
| Draw limits | Zero overages in command session `71033`. The mounted test unit is at 262,037 of 262,144 bytes. |
| Draw whitespace check | `20270101T080112142Z-56838-9boaki` |
| Native viewport test | Managed request `1044` pending |

The TypeScript [JPEG metadata cursor](ts-scene-jpeg-header-bounded.md) uses funded marker and TIFF steps. Its [page export follow-up](ts-page-stream-contract.md) uses the already computed JPEG frame information in PDF and EPS and borrows the original compressed source. All 135 scene tests, 14 picture tests, and 18 serializer tests passed for that checkpoint. The PNG segmented export is in progress.

The remote fleet and scheduler responded. All eleven enrolled execution workers reported draining and no execution headroom. The three hosts reported free by telemetry had no execution worker. The five release jobs were live when polled at 08:01 UTC and the two producers remained in capacity admission. The Pages manifest is still the previous preview, verified by `20270101T080112213Z-56839-jrcr2g`. Native verification, signed browser acceptance, and Pages promotion remain outstanding.
