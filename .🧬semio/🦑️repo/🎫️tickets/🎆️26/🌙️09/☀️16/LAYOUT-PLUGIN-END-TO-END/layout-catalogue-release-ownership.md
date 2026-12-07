# Catalogue pointer release ownership

The linked-asset placement journey exercised the public catalogue grip and left the document at one frame. Separate source and Canvas2dHost listeners both observe pointer release on the window. Their order can differ after the receiving canvas remounts. The independent JSDOM fixture reproduced source-first loss before the change.

The source now records its owned payload against the exact release event before retiring active drag state. Canvas2dHost supplies that event when it reads the payload. This works whichever listener runs first. Cancellation clears active ownership without publishing a release. Unrelated events receive no saved payload.

The JSDOM oracle ran the authored catalogue controller against three shared cases. It reproduced source-first loss before the fix and passed both listener orders and cancellation afterward. TypeScript syntax parsing passed for all three production files and the existing framework test file. Full Chromium catalogue placement and SVG download still require a successful run. Diagnostic retry `20261206T112914648Z-71861-yd2mob` is queued.
