# Draw production verification, 09:03 UTC

- [Vector canvas publication](./draw-vector-publication-jan01.md) borrows the manifest content directory, reuses unmodified request rosters, and uses indexed group lookup. The SQLite mutation oracle and source limits passed.
- [SVG image slice](./svg-image-slice.md) maps cover sizing and alignment into Draw's crop coordinates. The full TypeScript importer suite passed 112 tests, including the independent Sharp pixel oracle for six alignments. The Rust importer still needs its native fixture run.
- [Painted stroke matching](./select-same-painted-strokes.md) compares authored patterns and gradients in Select Same Stroke and Select Same Appearance. The shared TypeScript fixture passed three tests and 144 assertions, with a lodash oracle. The Rust document-level regression is pending.
- [Text-overlay geometry](./text-overlay-geometry-performance.md) caches layout bounds across caret blinks and computes bounds with a single scan. Independent Node and D3 checks passed through 160,000 stops. The component test waited for capacity and its additional request was withdrawn.

The Rust grammar audit reported no new diagnostics in its 38 selected files. The direct-call audit found zero arity mismatches in 134 changed Draw and related framework Rust files after repairing the SVG stop-style context calls. That audit checks unqualified calls to unique local functions and exercised a deliberately mismatched fixture. Native type and runtime checks still depend on the compiler. Scoped whitespace and the six release-policy tests passed.

The native Wasm and Vite producer run handles remain active and are waiting for host reservations. The same candidate watcher, signed browser suite and promotion are active. The Pages checkout still advertises the previous preview. No production promotion receipt exists.
