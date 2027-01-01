# R387 local IFC editor release

The runnable Pages build is staged in [ifc.semio-tech.com](/Users/ueli/Documents/ifc.semio-tech.com). The December 27 proof of concept was met by the earlier R373 delivery. R387 adds certified straight-line and subdivided solid edges, per-face color and opacity, and shared geometry preparation across occurrences. Independent placement and byte-exact native IFC export are preserved.

| Evidence | Result |
| --- | --- |
| Installed manifest | `5779bac266746a3afa544128662346917a5983f76c2c77f51404e247624ba185` |
| Physical inventory | 10 assets totaling 7,070,405 bytes. `20270101T071444116Z-67655-iujptc` |
| Source build and physical Chromium smoke | Ordinary installed source produced the exact qualified package. Two browser cases and 14 assertions passed against the physical checkout. `20270101T071348758Z-54270-yk29wk` |
| Focused candidate qualification | 17 unique files, 19 executions, 26 cases and 261 assertions. Native checks and Chromium and WebKit preview coverage. `20270101T071040266Z-23269-70tzke` |
| Publisher and registry validation | Gate tests `20270101T071339178Z-53202-qj30t0` and strict TypeScript `20270101T071358913Z-55569-be1j8q`. |
| Source and Pages receipts | `7adab7734088d5a56fedec6be85ddfe46dba9bbb1c9fe5361dd8caa57f774be3` and `043515a4c2f3434729fd3bdbd451aa5bc98215bc7b6fdab3ef2d3b886e2bc20b`. |

The preceding R379 baseline covered 425 unique files, 758 cases and 28,940 assertions. The R387 counts describe its focused successor qualification. The user controls commit and push. Managed two-user mounted acceptance still requires the real BIM component descriptor and actor binding. [R379 baseline](ifc-r379-physical-release.md) · [Native compiler custody](native-ifc-compiler-custody-jan01.md)

The same two physical smoke cases passed in WebKit. Playwright's bundled Firefox stopped before running product assertions because it could not open its temporary profile. The stock Firefox proof uses an isolated profile through the repository's existing BiDi driver. Cross-engine receipt `20270101T071845246Z-93495-gubupl`.

Stock Firefox 162.0.1 passed native opening edits, updated canvas, and exact IFC export with a verified isolated BiDi profile. Receipt `20270101T072448683Z-41652-t9bsps`. Chromium passed four stalled-import recovery journeys and 55 assertions against the physical files. The browser test accelerated only the stalled worker's inactivity timers and asserted their production intervals, stale-reply fencing, draft preservation, and exact IFC export. Receipt `20270101T072658246Z-57883-5m5fvy`.
