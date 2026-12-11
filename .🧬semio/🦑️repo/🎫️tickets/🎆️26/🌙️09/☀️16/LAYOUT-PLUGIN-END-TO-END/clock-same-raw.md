# Same-Raw Clock Comparison Guard

The retained Layout publication identifies raw component SHA-256 `9ca70025e71edc8e247ec949b868c8a42706896666fd9e766facda0b5455c4bc`. Its transpile receipt has three core modules, and its final loader differs from the pre-rewrite transpile loader. The full official receipt is under `.cache/b/p/m/browser/prototype/modules/.r/📏️layout/receipt.json`. The shared worker SHA-256 is `42a9569a2699b424afc40148376f047b018f277e5c7c7514f35ea99af7ac0840`.

The synthetic guard in `clock-same-raw.ts` compares the complete core name and SHA-256 set across the transpile receipt, the full published receipt, and independently calculated alternate file digests. It rejects missing, extra, duplicate, or changed cores. Its route selector matches only the exact URL path and ignores query strings. The eight synthetic cases in `clock-same-raw.test.ts` passed under `repo tools exec --light bun`; the first test run failed because the implementation was absent.

The unexecuted `clock-same-raw-prepare.ts` imports the official async stripping/transpilation and final loader rewrite helpers and actual host shim. It checks the raw component, admitted native compiler, worker and baseline receipt before preparing files exclusively under a fresh ticket-generated directory; it refuses unequal core sets and records the alternative loader and host digests. Its imports and missing-name refusal were checked with the pinned Bun tool. The actual large transpile and proof have not run, so the script remains unvalidated against the real artifact.

The diagnostic runner now owns one existing-publication listener and an isolated localhost proxy at port 6084. It verifies all published module files and the worker through that proxy in each mode, then runs the existing timing-only SVG browser driver sequentially. The proxy checks upstream proof digests, verifies replacement bytes before use, records every response, and rejects an upstream mismatch. The runner requires both browser sessions to actually load the worker, both substituted paths and all three cores, requires identical upstream request/response observations across arms, verifies each SVG media result and digest, and compares the physical SVG bytes. It writes a comparison only after all checks pass. The proxy has synthetic tests for exact-path replacement, corrupt replacement and upstream mismatch; the runner was syntax/import checked and refused missing arguments.

No actual alternate transpilation or browser run has occurred. The complete real-artifact path, listener behavior, browser resource sequence and media equality remain unvalidated. A rejection of differing resource sequences invalidates the run; it is not evidence that the underlying optimization failed. The timing result would be an isolated diagnostic, not official publication or proof that the optimized lowering was selected at runtime.

Once the controlled work queues and host capacity allow it, run these **sequentially**, each with the specified machine-wide reservation, from the checkout root. The names must be fresh. The runner owns and stops its canonical listener and proxy; no second listener should overlap.

```sh
repo capacity run --memory=6144 --cpu=3 -- repo tools exec --light bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/LAYOUT-PLUGIN-END-TO-END/clock-same-raw-prepare.ts' clock-hybrid-diag-20261210
repo capacity run --memory=6144 --cpu=3 -- repo tools exec --light bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/LAYOUT-PLUGIN-END-TO-END/clock-same-raw-run.mjs' clock-hybrid-diag-20261210 clock-ab-diag-20261210
```

The names were unused when this note was written. These commands are specific to this machine's captured source, compiler, raw and worker hashes; they fail closed on drift. Outputs and private logs go under the ticket generated folder.
