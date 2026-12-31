# Rewriting generated graph mount

The model mounted missing `rewrite_lhs`, while its sole authored `🛂️manifest.json` identifies `rewrite-rule`, its generated registry names only `rewrite-rule`, and the graph preparation emits only that graph. A tracked-source search across framework, plugins and hub found no `rewrite_lhs` consumers, only the stale mount. Removed that declaration; no generated source was reconstructed.

`rewriting-generated-graph.test.ts` validates the neutral manifest with Ajv and compares it against model mounts, generated registry and existing Rust source (1 test, 4 assertions; run 20261230T163724270Z-73642-33w0kw). `repo limits` now resolves the model closure with zero over; the host closure has 29 of 32 source files. Compilation remains dependent on the coordinated native build.
