# Retained raster preview

The picker first asks the decoded global cache. If that entry was evicted, the properties renderer supplies a callback borrowing the fresh mounted scene. It uses the picker's document-asset ordinal directly into the scene asset vector, checks that the stored ID still matches, verifies the complete nonempty sample extent, and encodes a bounded thumbnail from shared pages. A stale scene, mismatched key, missing ordinal, or passed-through empty raster has no fallback.

The language-neutral fixture under the play-app tests is consumed by a native regression for an absent cache entry, exact retained pixels, stale scenes, key mismatch, missing ordinal, and third-party PNG reading. Static checks confirmed the fixture and wiring; native tests were not run. An attempted independent Sharp fixture check was blocked by the node REPL module loader's unsupported package.json import.
