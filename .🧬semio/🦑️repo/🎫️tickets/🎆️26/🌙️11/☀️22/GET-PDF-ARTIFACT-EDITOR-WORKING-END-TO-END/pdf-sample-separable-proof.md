# Unified separable PDF sampler proposal

`pdf-sample-separable-candidate.rs` contains one readable tap precomputation and one compositing loop for both currently mounted diagonal and proposed exact quarter-turn inverse affines. It stores a single `swap` choice: the horizontal source axis and vertical source axis exchange their fixed/varying arguments for a quarter turn, and the saved row/column pair indices exchange accordingly. The y → x → row → column iteration, bilinear operations and channel summation remain exactly ordered as in the saved original. If neither condition applies it invokes the untouched `sample_image`; if both apply, diagonal wins. Any non-finite probed coordinate also invokes the original. This assumes the current pure `PageImageGeometry::advance` closure, not an arbitrary effectful or stateful function.

The exact suggested product seam is to replace the mounted `sample_image_diagonal` function with the ticket's `sample_image_separable`, retain the existing `sample_image` as fallback, and change the single call in `PageImageGeometry::advance` to:

```rust
sample_image_separable(
    image, self.size, self.opacity,
    self.inverse[1] == 0.0 && self.inverse[2] == 0.0,
    self.inverse[0] == 0.0 && self.inverse[3] == 0.0,
    |dx, dy| {
        Some(apply(self.inverse, (x as f64 + dx) / scale_x + left, (y as f64 + dy) / scale_y + top))
    },
)
```

This is a proposal, not a product edit. Recheck the live source and active release's exact compiler/lease state before mounting.

Run `20261228T161402906Z-66362-8imc2b` of `pdf-sample-separable-check.py` extracts the live mounted diagonal function and affine `apply`, asserts the mounted general fallback equals `pdf-sample-baseline.rs`, and compares baseline with unified output bit for bit in 201,440 seeded/random/extreme cases on each target. The 200,000 random cases also compare the mounted diagonal implementation with the baseline. Cases cover quarter turns with both signs and reversed geometry, diagonal and general transforms, transparent and short buffers, signed zeros, non-finite and extreme values. The four neutral rotated expected results from `pdf-sample-quarter-cases.json` match an independent Pillow/Python scalar reference on native and WASI.

The same run compiles an actual pinned `wasm32-wasip2` command component and executes it through the already installed Jco/Preview 2 runtime. Both native and WASI pass the same-target bitwise comparisons and all four independent reference pixels. This is extracted-code execution with a small RasterImage shim, not a linked PDF component, browser test, effect/ownership proof or a broad cross-platform mathematical proof.

`pdf-sample-separable-calls.json` supplies the neutral source-call law. Real instrumented sampler calls show baseline → unified counts of 16 → 8 for both quarter and diagonal, 16 → 16 for a general transform, and 16 → 17 for the tested immediate non-finite fallback. The counter is a test instrument around the pure source computation; production code does not use it. The exact counts establish that the quarter path takes fewer source evaluations rather than merely timing noise.

The run also measured five alternating native quarter-turn trials, 150,000 calls each: baseline 33.144, 33.951, 34.053, 32.570 and 35.035 ms; unified 21.604, 20.875, 21.021, 20.702 and 26.705 ms. Medians 33.951 and 21.021 ms are about 1.62× throughput for this local benchmark. It is not a WASI timing or page-level performance claim. No product file or heavyweight build was changed for this proposal.

## Mounted-source verification

The parent mounted the reviewed unified function and its call after its release guard. `pdf-sample-separable-check.py --mounted` explicitly extracts `sample_image_separable` from the live page-picture source, verifies that it exactly equals the reviewed ticket candidate, and checks the actual call including both inverse-axis predicates and original `apply` closure. It separately asserts the live general sampler equals `pdf-sample-baseline.rs`. The historical pre-quarter diagonal function comes from `pdf-sample-diagonal-mounted-baseline.rs`, independently checked against the parent snapshot `pdf-sample-diagonal-mounted-before-quarter.rs`; it is not misidentified as the current mounted implementation. Without `--mounted`, the script instead tests the ticket candidate and historical snapshots.

Mounted run `20261228T161631134Z-81690-wouquk` passed native and an actual wasm32-wasip2 Jco/Preview 2 component: baseline and live unified produced identical same-target bits in 201,440 seeded/random/extreme cases, while the historical diagonal also matched the original in the 200,000 random cases. All four independent Pillow/Python rotated reference values matched on both targets. Instrumented quarter/diagonal/general/immediate-nonfinite source-call counts were respectively 16→8, 16→8, 16→16 and 16→17. These are extracted functions with a small RasterImage shim, not a fully linked product build, browser test, or a claim that every target has identical floating-point behavior.

Five alternating local native mounted quarter-turn trials of 150,000 calls measured baseline 36.234, 36.720, 36.235, 36.781 and 38.938 ms; live separable 23.007, 22.542, 22.677, 22.337 and 22.381 ms. Medians 36.720 and 22.542 ms are about 1.63× for this limited native microbenchmark, not a whole-page or WASI timing claim. This verification used the light wrapper; no Cargo build or product edit was made by the verification task.
