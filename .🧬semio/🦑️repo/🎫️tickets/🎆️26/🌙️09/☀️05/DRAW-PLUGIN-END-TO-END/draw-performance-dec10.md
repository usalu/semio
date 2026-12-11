# Draw Performance and Productive Workflows

The current [browser workflow report](draw-browser-workflows-dec10.md) records real import, editing, grouping, and startup evidence on the held Draw prototype. Isolated SVG imports passed at 48, 192, and 768 shapes. The longer sequential journey still has an unresolved timeout. The base editor, two-layer grouping, and 48-shape nudge and undo passed with independent PDF pixel checks.

The full Draw TypeScript gate passed 723 tests and the strict compiler check after the [font workspace change](font-context-export-performance-dec10.md). One whole-gate run took 2.197 s for Regional Context and 1.185 s for Unsupported Country Context, compared with about 48 s and 46 s on the earlier whole-gate run. The two runs had different host load. [Verification and capacity details](draw-verification-capacity-dec10.md)

The earlier verification established editor and viewer correctness on source cut `0493f01b9a5994a7f8deacf2c99aead97f0ecbdd504ba3f49fbe8c9e73b92a4e`. It covered a small demo, one rectangle gesture, clipboard actions, history, and PDF export and reopen. [End-to-end verification](draw-end-to-end-dec10.md)

The [feature and coverage audit](workflow-coverage-audit-2026-12-10.md) identifies current commands and their test evidence. Productive-document coverage still needs representative geometry size and complexity, layer and selection workflows, editing and navigation measurements, and browser and native checks on the resulting implementation.

## Browser Measurements

The existing Draw journey now records navigation to readiness and painted demo, both example switches, paste, cut, pointer-up to committed layer, undo, redo, and reload to restored layers. It keeps existing PDF export timings and correctness assertions. These are elapsed times through the observed UI state. The polling and pixel assertions contribute to the measured values. The scale run independently waits for a changed canvas screenshot after the layer commits; this interval includes capture overhead rather than measuring frame presentation alone.

The scale run also aggregates published guest-turn timings and reported drive steps during both example switches. A live observer avoids relying on the browser timing buffer's retained history. The existing native Demo-to-Blank fixture now records poll and maintenance durations, repeated status, empty work, and blocking reasons without printing inside the poll loop. No current run has shown that the historical 9–15 second switch or guest-step count is resolved. [Current example-load audit](example-load-current-audit-2026-12-10.md)

The optional `--vector-workloads` path adds SVG imports of 48, 192, and 768 mixed rectangles, ellipses, and quadratic paths after the regular editor journey. Chromium's XML parser independently checks how many SVG elements were authored. The journey checks the exact resulting editable layer count, then independently renders an exported PDF and checks its artboard dimensions. Strict Ajv fixture validation and harness syntax checks passed. Browser execution is pending.

The exact retained launch reached browser support publication but terminated when the lease gate refused a Cargo registry wait while the overlay was held. The registry holder was an active MCP build, so it was left running. The retained route still enters Cargo preparation even when the expected Draw products exist. The existing received-cut React host can be reused only after the parent verifies the complete held component, renderer, font, support, activation, and source identities. A ready-artifact startup path should preserve that verification without entering Cargo preparation.

The diagnostic fallback is queued to run the new workflow against ordinary publication `f7a274011397bf058a1a6481`. The [workload runner](run-draw-workload.ts) requires the expected served component digest before it starts the journey under a browser capacity grant. It starts only after the host is ready so it leaves capacity available during host startup. The diagnostic result can exercise the workload and find bottlenecks in those pinned bytes. An optimized fresh source cut still needs matching browser and native checks. Measurements should identify component, host, locale, renderer, workload size, and whether navigation is cold or warm. Multiple samples and stable work-count invariants are needed before assigning regression budgets.

## Repository Ingress

The baseline launcher exhausted its retries because the prepared playground imported an absent `verifyPreparedDescriptorEmitterV1` from the emitter owner. An existing neutral fixture reproduced eight failed checks and independently confirmed the case expectations with Ajv and SQLite. The restored owner verifies the original invocation, exact held source root, recorded Cargo origin and toolchain input, actual source and Cargo freshness, and the published pin under artifact custody. The focused suite now passes all nine checks. The retry advanced into managed browser Wasm preparation.

The diagnostic launcher subsequently exposed an absent prepared-child request projection. The restored projection strips only the parent-verified emitter pin from the exact retained CAD child. The parent declares that one child request explicitly, and existing custody checks still refuse changed variants and digests. Both focused tests reproduced their missing export failures and passed after the repair.

## Implementation Work

The point query now skips distant contours using the prepared painted bounds while preserving exact contour queries around the pointer. The TypeScript tests passed. On a 625-path grid, a distant miss dropped from 5,002 to 627 work units, a backmost hit from 5,001 to 633, and a center hit from 2,505 to 321. Three.js agreed with the picked shapes. These are deterministic work counts. Native verification and browser latency measurements are still in flight. [Point-picking results](point-pick-bounds-dec10.md)

SVG path export now writes segments into the attribute buffer, removing each segment's formatted temporary and the separate path buffer. JSON schema and XML fixture validation passed. All 46 native drawing-kernel tests passed, including full byte equality and independent parsing of the small segment-variant fixtures and a 10,000-point path. Source and fixture hashes matched at admission and completion. No end-to-end SVG timing result is available yet. [Export investigation](draw-io-export-investigation.md)
