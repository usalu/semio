# Draw pane scans and natural-size cache reuse

Draw now resolves the committed camera and viewport measurement once per pane for each raster decision. It scans the prepared drawing against one bounded batch of measurements at a time. The batch uses the framework's 64-window admission capacity and iterates through all batches if an in-process caller supplies a larger roster. Each image or pattern needs at most one lookup by source identity per batch. A raster can still qualify through any pane that sees it at sufficient density.

Scene preparation now shares natural-size pixel pages across Whole requests and screen tiers that ask for at least that many pixels. Screen tiers that actually reduce the image retain separate cache keys. Cached page hits still consume the scene's existing sample-byte budget. [Picture cache implementation and checks](draw-asset-raster-preparation-dec30.md)

## Verification

- All 28 independent Three.js geometry cases passed in `20261230T081329031Z-31740-g95p9p`. The new case puts the only qualifying pane after 64 offscreen entries. The native fixture also counts pane reads.
- The mounted Rust current-source check passed in `20261230T081329031Z-31739-8rs60o`. The standalone Rust proof input was generated from the production visibility helpers and the framework roster constant.
- Independent Sharp checks passed 12 assertions in `20261230T081255469Z-79963-vjl1nk`. Three focused native cases were submitted through the repository's Rust test tool. The actual Rust execution is pending.
- The two release producers, Pages staging, browser acceptance, and promotion receipts remained live during the 08:10 UTC check. Both producers were still waiting for machine memory admission. The installation still contains the previous preview.

The focused native suite is tracked by run `20261230T081558292Z-55483-b79ijt`. The repository test runner resolved the three tests into their editor, scene-support and scene-companion library packages. The receipt is live and the tests have not executed yet.
