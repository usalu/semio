# Cargo grant peaks source-selection audit

The live canonical TypeScript readRustSourceClosureV1, run on cargo-grant/🦀️.rs with macOS/aarch64 cfg, succeeds with four files and contains the explicit child 📈️peaks/🦀️.rs, SHA-256 e7d2e2ad00a1d6ffad547efde1f570399e4599ffe0c460fe4b9e73a96b55066d (20261228T162450885Z-10511-svl7r7). This is an authored live source read, not the failed frozen preflight view.

The reader native-build/📥️source/🟦️.ts:72–89 derives an explicit path relative to the containing file at file scope, probes its provided reader, and emits process.source.unresolved-module when the candidates found are not exactly one; a concurrent-rewrite signal has its own concurrent-edit handling. This is compatible with a source view that did not contain the child or with a different reader, but the live result cannot establish which applied to the failed capture. No source, policy or scheduler change was made.

The later candidate frozen root /Users/ueli/.l/3f08/c/6beabbe1d3a2 also passed the same reader with four files. Its parent SHA dc41697dd03e0cf96d0c57decf108fcd1f85e2d7710b9ba1cfa11608229612bb and child SHA e7d2e2ad00a1d6ffad547efde1f570399e4599ffe0c460fe4b9e73a96b55066d exactly match live (20261228T163858449Z-64413-34mbg3). This candidate was not identified as the failed worker request cut.
