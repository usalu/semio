# PDF Staging and Fresh Connected Source (2026-12-09)

The official browser owner is already being run separately. Its verified staged proof must describe the current `.cache/b/p/m/browser/prototype/modules/📘️stdio-pdf` product, and the actual official instance must contain the same fingerprint. `acceptance.ts` requires the official loopback URL, the actual instance path and that proof together; it verifies both product and instance before the journey, forces one worker, verifies browser-delivered core bytes and checks the product again after the suites. The exact final command from the workspace root is:

```sh
PDF_OFFICIAL_URL="$ORIGIN" PDF_OFFICIAL_INSTANCE="$INSTANCE" \
PDF_ACCEPTANCE_STAGED_PROOF="$PROOF" PDF_ACCEPTANCE_CONNECTED_REPORT="$CONNECTED_REPORT" \
PDF_ACCEPTANCE_JOBS=1 repo tools exec --light bun -- "$T/acceptance.ts" gates e2e
```

Here `T` is the absolute ticket root; use the actual origin, instance, verified proof and completed connected report printed by the respective owners. Leave `PDF_ACCEPTANCE_WASM_DIR`, `PDF_ACCEPTANCE_DESCRIPTOR_DIR` and `PDF_ISOLATED_EDITOR` unset for this verified-product route. A completed report must have `pass: true`, both stages and all checks and verdicts passing; invocation alone is not evidence.

For connected activation, the existing `🗑️generated/connected-activation-root` points to a directory that exists, but its PDF fingerprint has not been compared to the new browser proof. The old Space and Stdio wasm-directory pointer files are absent. `activate-connected-space.ts` can instead use a completed prototype two- or six-file `PDF_CONNECTED_COMPONENT_CUSTODY` receipt containing Space and Stdio and the new `PDF_CONNECTED_COMPONENT_PROOF`; it verifies component bytes and the staged PDF fingerprint before publishing its new activation root. The prior `prerequisites-custody-LU4pBk` is old and not established current. The managed `capture-pdf-wasm.ts` produces a six-file custody when issued prototype Cargo provider authority, but requires a compiler admission; use actual completed custody, never the four-PDF-only fallback for Space and Stdio.

After fresh staged proof and matching activation are available, the connected command is:

```sh
PDF_CONNECTED_COMPONENT_PROOF="$PROOF" SEMIO_BUILD_MODE=release \
SEMIO_REPO_SEAL=sealed SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off \
repo --tool=semio exec --projects=os-hub -- repo "$T/connected-pdf-owner.ts" run-fresh
```

`run-fresh` rejects `PDF_CONNECTED_SOURCE_ROOT`, `PDF_CONNECTED_SNAPSHOT_SOURCES` and `--auth-only`; it captures a managed checkout snapshot with `withCheckoutSnapshotV1`, prints its digest and root, and retains its scoped holder across the existing connected owner, including release MCP and Hub builds, trusted catalog materialization and the browser journey. The standalone snapshot `capture` CLI exits with its process holder, so its root alone is not a continuous custody handoff. The connected owner rechecks activation and proof, verifies MCP generated prerequisites in the cut, binds captured and published MCP executable, binds captured and published Hub executable, and validates/publishes the selected `stdio,stdio-pdf,gis,space` catalog before the peer run. It prints the completed connected report path; retain that path and the run's source digest. Browser prototype proof, connected source cut and separately compiled acceptance gates have distinct provenance and are not claimed to be one immutable cut.

Read-only preflight at this audit: the live MCP generated-prerequisite function returned `[]` (run `20261209T145234503Z-71496-df0ql9`), and the actual release font publication `.cache/b/p/m/infinite/release/fonts` contained both `.semio-artifact.json` and `🔤️guestslim-typst-fonts.bin` (run `20261209T145207096Z-70974-vdo9jv`). Presence is not a freshness proof and the MCP check does not prove that the captured cut contains the generated inputs; the managed owner remains authoritative. Its font preparation checks those files and invokes the managed packer/publication only when missing. No release Hub, MCP, font or browser build was launched for this audit.

The source-handoff fixture was created before implementation, then passed together with the MCP binding test (two tests, 20 assertions; run `20261209T145218824Z-71174-q2bpmv`). The nine-file proof subset including the handoff test passed 15 tests, 183 assertions (run `20261209T145241370Z-71657-wdp3o5`). The fixture models success, failure and cancellation with a SQLite event oracle. No real fresh snapshot or connected journey was run in this audit.
