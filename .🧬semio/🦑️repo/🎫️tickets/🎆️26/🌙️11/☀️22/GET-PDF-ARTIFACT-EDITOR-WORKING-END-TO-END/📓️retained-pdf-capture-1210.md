# Retained PDF WASM capture

`capture-pdf-wasm.ts` accepts the paired `PDF_CAPTURE_SOURCE_ROOT` and `PDF_CAPTURE_SOURCE_DIGEST` variables. It holds an existing managed snapshot for the full capture, requires the full digest, uses its projected Hub manifest with the admitted provider's `sourceRoot` option, and rechecks the held snapshot and captured view. A retained capture requires exact Cargo cwd and manifest, four matching staged hashes with cut-contained physical unit manifests, and records the source root and digest beside the existing observation and output hashes. Default and prerequisite capture behavior remain available. `--pdf-only` selects the four PDF components without the separate Space and Stdio prerequisites.

The language-neutral fixture first failed because the new observer did not exist. The focused Bun suite passed 2 tests and 15 assertions, including a Python oracle, and the harness parsed. No native build was launched; the provider's actual lock handling and completed observation must still pass on the real cut.

From the workspace root, with the ticket path expanded to its absolute path:

```sh
SEMIO_BUILD_MODE=prototype PDF_CAPTURE_SOURCE_ROOT=/Users/ueli/.lv/o/3f08/c/d25f534d7279 PDF_CAPTURE_SOURCE_DIGEST=d25f534d7279f270fffd854a189d20885e83dc483887ff1a6728f233c956abd7 repo --tool=semio exec --projects=os-hub -- repo '<absolute-ticket-path>/capture-pdf-wasm.ts' --pdf-only
```
