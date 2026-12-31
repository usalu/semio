# Canvas inactive matte

The Canvas2D compositor previously skipped invisible layers before traversing their compositing groups. An invisible-only matte therefore failed to open the destination-in scope and left the group content visible. The compositor now walks group boundaries for invisible layers and skips only their paint. Cached effect ranges stop at the actual group boundary, and effect-bearing mask scopes use full-surface composition.

The Canvas2D pixel suite contains language-neutral cases for invisible-only, zero-opacity, and mixed mattes in both alpha and luminance modes, rendered through the production compositor with the third-party native Canvas implementation. Repository test execution was requested through `repo test-file`; it was queued for host recovery at the time of writing.

Targeted Vitest through `repo tools exec --light` passed the Canvas scope suite (14 tests, run `20261230T172730274Z-94809-lxxt85`) and the effect-cache suite (14 tests, run `20261230T172730274Z-94808-fa283j`). The first effect run exposed unwanted retention of hidden effects; retention now tracks visible layers, and hidden-only effects bypass the cache. The queued `repo test-file` request was cancelled after the direct suites passed.
