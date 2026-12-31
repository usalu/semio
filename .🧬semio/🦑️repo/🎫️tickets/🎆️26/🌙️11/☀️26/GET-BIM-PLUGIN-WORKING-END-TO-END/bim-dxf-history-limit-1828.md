# One-shot inflate history limit

The optional Cargo-neutral layer bim-dxf-history-limit-layer-review.json is pinned at SHA-256 4d39a87f5812d2426efb37bd50e79c9152bf854fd1d4bbeb7e5790661dc8e8f3. It replaces the frozen inflater state and implementation objects, and adds a native regression test plus language-neutral fixture and schema. No manifest, lockfile, release orchestrator or shared source was changed.

The one-shot inflate function sets a cold-history output limit. Stored bytes, literal symbols and back-reference copies all check that limit before appending to history. An ordinary resumable Inflater and the retained-history path keep their existing unlimited/default behavior; inflate_head retains its extra-byte detection behavior. The result and refusal codes remain the same for the tested vectors.

This fixes a specific adversarial allocation spike. In 1739, inflate advances and appends history before checking whether output already reached 1 MiB. On this allocator, the 1 MiB + 1 fixture grew history from 1,048,576 to 2,097,152 capacity before rejecting. The exact-source paired probe in run 20261230T182728704Z-83644-y2twx7 showed the candidate refused at 1,048,576 without changing history length or capacity. This is a material avoidable transient allocation on that input; Rust Vec capacity and allocator latency are not universally bounded by the logical length. One local 40-sample alternating valid-stream timing gave median 4,828 microseconds baseline and 4,991 microseconds with the guard. This narrow synthetic result is not a cross-platform performance or interactivity benchmark.

Run 20261230T182445144Z-75783-j1bzt3 compiled exact staged cold inflater methods in isolation and passed the original codec/prefix corpus, the 1 MiB boundary, and schema-validated dynamic-copy, stored, fixed-literal and fixed-copy fixtures against Node zlib. It also checked inflate_head. The retained-history extraction in run 20261230T182505085Z-76996-3pk133 passed the same existing byte-turn and cancellation-cut proof; it does not exercise funded effect receipts. Run 20261230T182549128Z-79067-31wer9 checked production and AJV review schemas, path protections, staged/frozen preimages, independent SQLite selection and Node zlib vectors. The staged native regression uses the existing miniz_oxide dev dependency as a third-party oracle but has not compiled or run.

This is not a complete physical cleanup fix. Successful ChunkLoading completion and cold cancellation may still synchronously free the raw Vec; one-shot inflation still performs whole-chunk work with separate history and output buffers. Mounted cancellation effect accounting, segmented output, controlled owner retirement, and full native integration remain unproven.

Once the preceding candidate receipt is published and verified, this review can be applied through bim-candidate-layer.ts using its exact parent receipt SHA-256 and a fresh generated destination. For a sealed candidate that includes this layer, the native test target is:

```sh
SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- test --manifest-path '<ROOT>/🧰️framework/Cargo.toml' -p semio-framework-deflate --lib 'inflater::output_limit_tests::over_limit_history_is_not_appended_or_reallocated'
```

Require the test to be reported as executed. No sealed parent, lock closure, native build or runtime cancellation test was created by this preparation.

Proof SHA-256:

- bim-dxf-history-limit-proof.mjs: 65732078b7f3c6e86219c9cd1f728019d15de0b565c4f7b968616c1419aa5ddc
- bim-dxf-history-limit-retained-proof.mjs: be2a61332466884658f9400d88b90e65efb6b74bccc3d1c2be2e2027a49e5722
- bim-dxf-history-limit-layer-check.mjs: f2a44da3bee7b8ec1a0acd39a8ea3dd8e47f88531d4525bfbe35a77481436468
- bim-dxf-history-limit-timing.mjs: 9c9d1973dd96384887d6362fccb47d6a8bccf1f015e2e5c770277a1f7d9d8072

For a standalone governed closure, only if the orchestrator has not already published the output, substitute the verified mounted receipt's SHA-256 and the ticket's absolute directory:

```sh
SEMIO_LANGUAGE=en repo tools exec --light bun -- '<TICKET>/bim-candidate-layer.ts' '<TICKET>/🗑️generated/bim-candidate-source-mounted-dxf.json' '<MOUNTED-RECEIPT-SHA256>' '<TICKET>/bim-dxf-history-limit-layer-review.json' '4d39a87f5812d2426efb37bd50e79c9152bf854fd1d4bbeb7e5790661dc8e8f3' '<TICKET>/🗑️generated/bim-candidate-source-dxf-inflate.json'
```

The current source runner already selects this exact review after the mounted DXF layer and before tooling. It is the normal handoff; avoid racing a standalone invocation with that runner.
