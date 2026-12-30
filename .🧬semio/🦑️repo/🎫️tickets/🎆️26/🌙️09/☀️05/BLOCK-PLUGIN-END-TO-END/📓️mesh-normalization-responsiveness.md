# Model normalization responsiveness

No `normalizeModelMeshAsync` symbol was found in the current framework or plugin tree. The original picker uses `normalizedOriginalModelV1`, `sliced` and `modelGlbStepsV1` in the ShellHelpers model-file module. The generator is the existing resumable interface; no model-specific worker was found in that module. The wrapper yields to the event loop after 16 ms only when a generator step returns and checks the abort signal after that yield.

OBJ yields every 2,048 lines, binary STL every 2,048 facets, ASCII STL every 2,048 lines, and PLY every 2,048 rows and later faces. Whole text decoding, individual long lines or faces, and face triangulation can still block a step. glTF performs JSON decoding/parsing synchronously, then the whole `dataUri` regex, base64 decode and copying loop synchronously within one generator step. GLB validation has synchronous JSON and document checks. Therefore none guarantees cancellation within a fixed time in every input case.

Ticket `🧪️normalization-responsiveness.ts` constructs a valid self-contained 16,777,588-byte glTF with a 12 MiB binary buffer and measures the live normalizer in Bun. Run `20261229T184044390Z-57804-icfbxb`: 65.3 ms elapsed, 51.3 ms maximum observed gap on a 4 ms timer, four timer callbacks, and 24.8 ms maximum generator `next()` step. The first JSON step was 8.8 ms and the second, containing `resolve(uri)`/`dataUri`, 24.8 ms. A separate preceding run observed a 43.5 ms maximum step and 40.8 ms timer gap. These are local event-loop measurements under variable load, not browser frame timing or a mounted release result.

The narrowest observed hot-path fix is to make the existing base64 resolver resumable across its existing 65,536-character chunks and yield to the existing driver between chunks, preserving exact input validation, byte output and abort semantics. JSON parsing and the other formats' non-yielding operations require separate treatment. The bounded glTF decoder change was subsequently implemented at 18:41:52, after earlier frozen release snapshots.


## glTF base64 change

The shared resolver now validates and decodes each 65,536-character block before yielding. The file-set and single-file routes use the same generator, and callers that consume the generator synchronously continue to do so. JSON.parse remains synchronous. A red test recorded the lack of a chunk boundary (`20261229T184130905Z-68882-jwl8l2`); focused green checks cover late invalid bytes and padding, exact shared glTF fixture JSON and binary, Three.js decode, the companion-set route, and actual async cancellation (`20261229T184223603Z-81369-ykx6sd`, `20261229T184158781Z-75532-mkma5q`). A production Vitest source case was added; the full suite was not run.

The same 16.8 MB local Bun sample after the change observed 94.8 ms total, 27.6 ms maximum timer gap, 18.9 ms maximum generator step, 18.9 ms first JSON step and 2.7 ms first base64 chunk (`20261229T184158781Z-75532-mkma5q`). These single-run timings vary with system load and do not establish browser frame performance.
