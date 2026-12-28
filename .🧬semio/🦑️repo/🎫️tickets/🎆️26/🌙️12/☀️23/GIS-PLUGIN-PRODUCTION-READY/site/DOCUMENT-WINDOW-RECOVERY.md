# Document source window investigation

The live parent explicitly mounts `🪟️window/🦀️.rs`, absent locally. Signed mesh reads found two divergent variants: g1-m01 (1,376 bytes; SHA-256 `ec53f3d66a04f3fce82cec12dc94fcd9a0ef4f926d24f954a265e94ba21f424d`) bounds all source reads; g1-m18 (1,617 bytes; SHA-256 `872618020d3201b2b0eb390be63f79e99a380f29baa0aab546158952de3eea94`) caches reads and delegates contiguous reads and scalar fallback without bounding. Other queried reachable peers returned missing or refused. Both peers have the same parent bytes as live, SHA-256 `11321a16b294e84c0f43805f2b914fa31488bae0b7682f04209d17cbb75cba4d`. Local held snapshot roots contained no copy.

The bounded variant matches the apparent parent intent, but only one peer supplies its bytes. No file was restored because independent agreement was required. No build was run.

Independent inspection of `RetainedWireByteSource` confirms original identity plus scalar, exact contiguous and bounded nonempty-prefix access. The parent supplies `range.1` as the window end. The g1-m01 implementation keeps the original identity and clips all three read methods to that end with overflow-safe range checking; the g1-m18 variant does not enforce the end on its contiguous methods or scalar fallback. The g1-m01 source has no nested module declarations. Restoration is being handled by the coordinating worker.

## Held range-window check

In held `2124db71c60f`, the window SHA-256 is `316465564e86463c0a8bdfd8abdf600c2c5535c52da8bf7e4b5bdc5b4d7074e3`. The caller passes `(start,end)`, and its driver reads at `range.0 + offset`, so the window operates on absolute indices and retains original source identity. Scalar and contiguous accesses check the lower and upper bounds; prefix access clamps to the upper bound. The included fixture resolves inside the held tree (SHA-256 `1ea2e55dd01b4ea95ea9740756ceffd4da061b16dd8c6fa5edb9f84953833218`); all three vectors independently matched Python slices, including nonzero start and empty range (run `20261228T175925730Z-36186-xl4818`). The Rust test was not run and no regression was established by this structural check.
