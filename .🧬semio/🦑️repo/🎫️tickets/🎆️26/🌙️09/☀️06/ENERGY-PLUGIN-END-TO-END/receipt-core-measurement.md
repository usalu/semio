# Receipt-bound core and gzip measurement

The existing `site/wasm-core-sections.ts` already streams raw/gzip section extents and has an independent Binaryen fixture. The additional detached `site/receipt-core-measure.ts` joins that kind of measurement to the actual captured source's component/transpile receipt validators and policy; it does not replace the build or publication owners.

When the real receipt-bound files have arrived and resource admission permits their streaming reads, invoke through the registered tool interface:

```text
repo tools exec --light bun -- <ticket>/site/receipt-core-measure.ts <source-root> <expected-component-source-tree-digest> <transpile-receipt> <component-receipt> <published-core> <gzip-core> <raw-transpiled-core-or-dash> <gzip-core-wire-ceiling-bytes>
```

Use the source root that owns the actual receipt schemas/policies and the exact expected `sourceTreeDigest` from the component authority; do not assume that field equals the full managed cut digest without checking that authority. Pass the exact published core name selected by the receipt, the actual Pages gzip of that core, and, when retained, the matching pre-optimization transpiled core. The last argument is an explicit per-core wire ceiling; the operator must obtain it from the applicable Pages policy. This is not a Pages total, a repository-wide site budget, or the Git single-file limit.

The checker asks the real owner to admit the component and transpile receipts, including stage key/optimization coverage; requires release and applied optimization; compares the expected source tree, canonical component-receipt digest and component wasm digest; and checks selected published core size and SHA-256. It streams the raw core and decompressed gzip sequentially, compares decoded byte count and hash, checks the explicit wire size, and reports standard section IDs/extents, function-section count, code-body vector count and each body extent. It reads the pre-optimization byte ceiling from the captured optimization policy. If the optional raw file is absent, its pre-optimization row is **receipt-declared only** and its function count is not measured; when present its digest, bytes and declared function count are checked with the owner bounds. The measurement limits decoded data to 1 GiB and at most 65,536 sections; these are checker limits and can refuse otherwise accepted input.

The scanner checks structural section lengths and function/code vector consistency, not all Wasm instructions, canonical section order, types, imported functions or browser semantics. Receipt linkage does not prove a live artifact lease, full component/provenance validation, optimized execution, publication correctness or Pages acceptance. Files can change between streaming passes; the owner must hold the real artifacts and recheck its normal receipts around use. Results are printed to stdout; if retained, place output under the ticket `🗑️generated` folder.

Schema-first neutral fixture `site/receipt-core-measure.fixture.json` and `site/receipt-core-measure.schema.json` are checked by Ajv. `site/receipt-core-measure.test.ts` validates the tiny core with the independent native WebAssembly validator, compares the existing section probe, exercises the actual captured receipt validator, and checks six negative source, ceiling, gzip, receipt, truncation and code-vector cases. Run `20261230T024755834Z-74412-m3qdks` passed. This used synthetic files only; **no actual guest, Binaryen, release core or Pages result has been measured by this checker**. No live source or release artifacts were changed.

## Checkout-local fixture verification

The receipt measurement test now derives its checkout and ticket paths from the script and uses the existing shipped-release component fixture with the matching transpile receipt fixture. It no longer needs a prior snapshot or a built BIM prototype receipt. Each invocation writes to its own generated fixture directory and sends nested Repo operations through the resolved checkout.

The current receipt owner, an independent WebAssembly validator and the separate streaming section probe agree on the positive case. The six mismatched source, wire limit, gzip, receipt and malformed core cases still fail as required. The test passed from the workspace in `20261230T083103597Z-57829-1bv7lz` and from the short BEM ticket directory in `20261230T083116817Z-58642-xyhmp7`. These are synthetic bytes and release receipts. Production linkage, optimization and browser execution remain pending.
