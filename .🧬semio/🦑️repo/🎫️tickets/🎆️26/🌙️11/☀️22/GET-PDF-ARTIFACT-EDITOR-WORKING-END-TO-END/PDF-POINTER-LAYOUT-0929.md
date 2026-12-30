# On-demand pointer layout

An ordinary active object drag changes the retained gesture coordinates. Previously every such pointer sample placed every page before reaching that operation, even though no page coordinates were read. The page reducer now computes layout flags first and obtains the page sheet on its first geometry request. Presentation, stale arrangements and ordinary object drag movement skip that eager placement. A pointer turn shares one sheet across its geometry requests.

The independent SQLite routes passed 11 cases for idle motion, active object drag, a changed arrangement, object press and release, presenting, text selection, crop and ink. The pinned compiler type-checked the extracted actual dispatch and pen/crop/presentation routines against those vectors, and parsed both complete mounted files. The detached port has counters ready for native execution. Runtime layout counts and browser frame timings remain unmeasured.

[Pointer vectors](pdf-pointer-layout-cases.json) · [Detached source checks](pdf-pointer-layout-native-check.cjs)

## Shared link checks

The retained reader and editor now check a modifier-activated link inside the same pointer turn as selection, so a link miss reuses the already placed sheet. The original armed tool still governs link activation before the reader falls back to text mode. The modifier miss previously placed every page twice and parsed the pointer payload in each path.

Eleven additional neutral SQLite cases cover reader/editor activation, link absence, the text and crop tools, presentation, secondary input and motion. The pinned analysis check included both mounted callers and the expanded detached tests. A product manipulation test targets a real annotation and internal page destination in both modes. Actual native execution and browser activation remain pending.

[Link vectors](pdf-pointer-link-cases.json) · [SQLite oracle](pdf-pointer-link-oracle.py)
