# Formal Acceptance Provenance Join

Start from the repository root while the official playground remains live. Use the actual observed paths and origin. If the launcher selected a short source-cache parent with `SEMIO_LAND_CACHE`, use the same value for each command below. The proof and connected acceptance must open the physical cut in the source-cache parent that produced it.

```sh
repo --tool=semio --language=en exec --projects=os-hub -- repo "$T/acceptance-official-smoke.ts" "$CUT_MODULE" "$SOURCE_ROOT"
```

Use the printed `product.json` path as `PROOF`. `CUT_MODULE` is the published PDF module directory for the actual source cut, and `SOURCE_ROOT` is its physical checkout snapshot.

Stage the connected activation with the proof and completed prototype Space and Stdio custody. The fresh connected owner captures its own release source, so scope the browser source variable to activation.

```sh
PDF_CONNECTED_COMPONENT_CUSTODY="$CUSTODY" \
PDF_CONNECTED_COMPONENT_PROOF="$PROOF" \
PDF_CONNECTED_COMPONENT_MODULE="$CUT_MODULE" \
PDF_CONNECTED_SOURCE_ROOT="$SOURCE_ROOT" \
repo --tool=semio --language=en exec --projects=os-hub -- repo "$T/activate-connected-space.ts"

PDF_CONNECTED_COMPONENT_PROOF="$PROOF" \
SEMIO_BUILD_MODE=release \
repo --tool=semio --language=en exec --projects=os-hub -- repo "$T/connected-pdf-owner.ts" run-fresh
```

Set `CONNECTED_REPORT` to the completed report printed by the connected owner. Keep the official playground live for the final joint run.

```sh
PDF_OFFICIAL_URL="$ORIGIN" \
PDF_OFFICIAL_INSTANCE="$INSTANCE" \
PDF_OFFICIAL_CUT_MODULE="$CUT_MODULE" \
PDF_OFFICIAL_SOURCE_ROOT="$SOURCE_ROOT" \
PDF_ACCEPTANCE_STAGED_PROOF="$PROOF" \
PDF_ACCEPTANCE_CONNECTED_REPORT="$CONNECTED_REPORT" \
PDF_ACCEPTANCE_JOBS=1 \
repo tools exec --light bun -- "$T/issue-acceptance.ts"
```

`T` is the absolute ticket root; `ORIGIN` and `INSTANCE` are printed by the actual official managed serve, and the origin must be explicit `http://127.0.0.1:<port>/`. Use its managed short data root, not an oversized ticket-local natural-file path. Do not combine the staged proof with `PDF_ACCEPTANCE_WASM_DIR` or `PDF_ACCEPTANCE_DESCRIPTOR_DIR`, and do not inherit `PDF_ISOLATED_EDITOR`. The issuing wrapper selects both stages and declares the native descendant requests required by the gates. The fresh output path is printed as `Acceptance report: …/🗑️generated/a-*/report.json`. Require terminal process exit 0 and report `pass: true`, complete stages, current inventory, all check exits, verdicts and coverage.

The full connected owner prints `Connected PDF report: …/🗑️generated/hub-local-*/evidence/connected-pdf-peers.json`; use that exact completed report, with `live-chrome-export.pdf` and `live-agent-export.pdf` adjacent. Preserve its owner log, source-cut identity, release MCP and Hub publisher/closure receipts and trusted catalog generation. The owner verifies the activation PDF roster against staged proof, builds and binds MCP output to its completed retained-source compiler receipt, materializes and validates the trusted catalog, then runs the journey inside the retained Hub and MCP lifetimes. Starting the owner or producing partial files is not success.

The acceptance e2e stage fingerprints all staged `.wasm`, `.js`, descriptor JSON and descriptor Pack files, checks equality to the staged receipt and official instance before browser tests, checks product stability after them, and requires English and German browser-received editor-core proofs. Its connected join requires exact report product equality, the two real peer and agent histories, stable product, catalog and cleanup, then SHA-256 matches and independent PDF reader oracles on both adjacent exports. This binds the connected browser product to the official staged product.

The gates separately run prototype package check/build/test, harness typecheck, the PDF workspace Cargo suite and a separate Stdio contract suite, plus native named verdicts and the clipboard oracle. They compile distinct prototype/native artifacts and the report stores commands, exit codes, logs, verdicts and a component receipt; it does not hash gate executables or prove their source closure equals the connected release build. Even when both stages pass in one invocation, byte identity or a single source cut across native gate, prototype browser and release MCP/Hub is not established by this join. Preserve each managed producer source snapshot identity and completion/publisher receipt, compare the relevant actual source closures and product receipt independently, and explicitly report any drift; do not substitute a release hash for a prototype artifact or claim a relationship the receipts do not prove.
