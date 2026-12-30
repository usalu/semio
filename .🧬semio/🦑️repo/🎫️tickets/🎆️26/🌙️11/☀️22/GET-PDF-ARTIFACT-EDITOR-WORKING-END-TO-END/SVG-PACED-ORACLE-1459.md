# Paced SVG independent oracle

Ticket inputs `svg-paced-vectors.json`, `svg-paced-oracle.py` and `svg-paced-oracle-test.py` define a 100×80 two-page red/blue fixture, stacked 100×160 document SVG and explicit 2,1,2 archive. Python ElementTree checks namespace, dimensions and viewBox; MuPDF independently rasterizes and samples page-center colors. ZIP checks exact unique ordered names, and repeated page 2 exact SHA-256 identity. Positive controls and wrong stack order, duplicate filename and wrong repeated content were exercised and passed. These are independently authored SVG controls, not product output or a browser run. The test corpus is intentionally limited to opaque vector color blocks; it does not certify text, paths, fonts, clipping or general rendering.

Call `svg-paced-oracle.py stack <document.svg>` or `... picks <archive.zip>` against actual candidate output after a corresponding red/blue PDF fixture is generated and verified. No product or shared acceptance files were changed; no build/browser was started.

## Layout correction and sealed gate

The original 160-point stack above is superseded: source `🔭️view/🦀️.rs:54` sets a 16-point gap, `🔭️view/📖️spread/🦀️.rs:47–74` places page tops at 0 and 96 for two 100×80 pages, and `📤️export/🦀️.rs:218–225` keeps the selected first viewport top in its viewBox. Vectors now require a 100×176 whole stack and viewBox tops 96,0,96 for picks 2,1,2. XML/MuPDF positive and negative controls pass after correction.

`svg-paced-journey.ts` generates the two-page source and requests whole and 2,1,2 SVG exports in each locale. Sealed plan requires a seal; acceptance validates names, repeated byte hashes, reader evidence and binds source/outputs to file digests. Both jobs are added to the files watcher and reconciliation group. Shared ticket files touched: `static-acceptance-plan.mjs`, `acceptance-evidence.mjs`, `wait-static-candidate.cjs`, `sealed-pages-groups.json`. The Node evidence test passed bilingual synthetic proofs, duplicate-name and tampered-file controls; TypeScript transpilation passed. Browser execution and real product SVG remain unverified.
