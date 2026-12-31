# Selected-body regression entrypoints

The following ticket-only Bun test entrypoints accept `IFC_POC_TEST_DIR` and `IFC_POC_TEST_MANIFEST`, authenticate the candidate before and after each case, and can be added to the existing browser registry without changing its runner:

- `ifc-selected-body-worker-browser.test.ts` — `4b098ad05fb1d1fccafbfcb8d34bb311b10f2bf22f45c4a38fe84e137bd2d5fc`
- `ifc-selected-body-refusal-browser.test.ts` — `a74d1e29e29d31c91b92ba2dcc297165b48e3246aa71b9b86641f961a83ac151`
- `ifc-selected-body-runtime-browser.test.ts` — `c81dfb2edf514bfea170daa6890033b64cca701dac62d8a772de892930ad7264`

Their shared ticket helper `ifc-selected-body-browser-helpers.ts` has SHA-256 `1a0fd624a83a20a0bad312aa07ba06e343b982080e5bb854d3eea6086e5d1726`; the existing inventory helper has SHA-256 `d74eb76f7d3685ece4f03e6c6e3bec700dfd2f637e9cb657538566da793d704a`. The existing browser suite fingerprint includes relative imports, so it will incorporate both helpers when the parent registers these entries.

Against raw `🗑️generated/r330-a`, authenticated manifest `9e9710532cd3b53421689db72acb064e5ff2f5abafab7e372c74106c47b53b82`, run `20261230T080336291Z-12163-fmmwym` passed 6 tests across 3 files with 322 Bun expectations. Each edition uses its authentic original energy file.

The worker UI test intercepts the real companion worker only at its response delivery, after actual geometry work has completed. It holds and cancels that result, releases the stale callback, verifies the prior editor and scene remain available, loads one selected body, cancels a held replacement without losing it, successfully replaces it with another body, then cancels another held result and opens the other edition before releasing the stale callback. All original mesh product IDs returned by the opened worker (117 IFC4 and 118 IFC2X3 in this fixture) remain focusable after replacement, and byte-identical exports establish retained source state. The refusal test checks the no-representation error, localized edited-source gate, preserved edit and export, undo, and source fidelity. The runtime test sends requests directly to the emitted worker: invalid product, mismatched edition and missing product are rejected; the original requested product has 1,814 vertices and 3,624 triangles with the independently established bounds, and progress reports the unchanged 8,000,000 work ceiling. It does not expose a caller-specified geometry limit because the emitted worker protocol does not accept one.

An initial run (`20261230T080039490Z-6134-nf71o4`) passed the UI cases but failed the runtime test because the application clears its upload input after opening. The final test uses a separate hidden file input owned by the test and passed in the full rerun above. No registry, ordinary source, or candidate transform was edited.
