# Draw viewport reuse

Panning the content-capable editor can reuse the retained outline, text activation bounds and artboard corner. Only an outline miss asks for the outline page's geometry. An empty set of required scene nodes returns immediately. The artboard corner is recomputed when root extents change, including when a previously largest root shrinks. Explicit artboards still take precedence. Initial fitting and receivers without content support can still require the complete scene projection.

Text targets now live with the retained picture in the gesture crate. The renderer reads their public projection instead of reaching across the crate boundary for private cache methods. Selection extent reuse also exposes its public gesture-crate interface and keeps its capacity bound with its owner. The text traversal composes each group's transform once, skips locked and hidden branches, and reads paged Unicode text directly. The shared fixture covers nested rotation, scale, multiline Unicode and a trailing newline.

Both SQLite fixtures passed. The limits check inspected the actual gesture and editor compile units with no near or over-limit findings. The direct-call audit found zero candidate arity mismatches in 136 sampled Rust files. Native type checking and the Rust projection tests remain pending.

The [camera publication race fix](./camera-commit-rapid-pointer.md) passed nine schedules using the production browser imports in a DOM harness. The [ungroup compositing guard](./ungroup-compositing-jan01.md) passed the shared 10-test suite and the independent masking oracle. Native ungroup execution remains pending.


The complete SVG importer Bun file passed 118 tests in `20270101T094430037Z-539-wrsasz`, including the final visible-overflow crop guard. See the [nested viewport verification](./svg-nested-viewport.md). The real import, scene preparation and SVG export matched Sharp within edge antialiasing tolerance on the final transformed nested viewport clip fixture. Chromium independently confirmed the visible-overflow case. The Rust viewport fixture is still pending. The release provenance gate now explicitly pins the editing gesture owner, scene projection, SVG style, ungroup command, and browser camera owner. All six source-policy checks passed.

The expanded 43-file Rust grammar check reported no new diagnostics, and scoped whitespace checks passed. The normal React canvas import still works. Native Wasm, Vite, the candidate watcher, signed browser acceptance, and Pages promotion remain active. The first two still await host memory, and Pages still holds the previous preview.
