# Camera Origin Instrumentation

`camera-origin-pinned.mjs` is a ticket-only Playwright probe against an explicit root origin and exact component SHA. It follows the existing Demo panel/selection sequence, captures before and after the Blank selection, asserts the served component receipt before and after, saves screenshots and a bounded chronological JSON report, and retains canonical refused-input warnings as failures. No product file is edited.

Response-only instrumentation records ledger issue and refusal (including full provenance and diagnostic), input-funnel plugin/instance and same-target load-gate state, direct actor input sequence/origin and target at dispatch and result/error, plus the same target gate state at the actual rejection. Separate gate begin/release/cancelling events show load ordering and identity. Records include wall clock and monotonic time; first 100 and most recent 400 relevant camera, replacement, gate and instrumentation events are retained. The report checks that required hooks actually loaded. A refused input still marks the probe failed.

Validation: `node --check` passes the runner. Nine anchors across current ShellHost ledger, input funnel, direct dispatch and document-load gate matched after Bun TypeScript transpilation; each instrumented JavaScript module parsed successfully. This is static validation only; no server or browser was started.

Runner from workspace root, with a unique fresh output path under the ticket generated folder:

```sh
PLAYWRIGHT_BROWSERS_PATH=.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright repo capacity run --memory=1500 --cpu=1 -- repo tools exec --light node -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/camera-origin-pinned.mjs http://127.0.0.1:PORT/ COMPONENT_SHA .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/🗑️generated/camera-probe-ID
```
