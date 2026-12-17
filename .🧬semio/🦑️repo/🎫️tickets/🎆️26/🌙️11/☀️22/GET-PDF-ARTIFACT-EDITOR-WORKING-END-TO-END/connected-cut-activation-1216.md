# Connected Cut Activation 1216

Connected activation can now select a grouped managed PDF cut with the paired absolute inputs `PDF_CONNECTED_COMPONENT_MODULE`, `PDF_CONNECTED_SOURCE_ROOT` and `PDF_CONNECTED_COMPONENT_PROOF`. The physical managed-product verifier checks the cut, source checkout, grouped component and browser receipts, descriptor and fingerprints. The proof bytes and verified identity are rechecked after the PDF copy and before activation pointer publication; the copied module fingerprint is also checked. An omitted pair preserves the existing unqualified selection. A partial pair, noncanonical path, mismatched cut or proof, or mutation is refused.

The managed lightweight selector regression passed three tests and 23 assertions, using shared cases and an independent SQLite selection oracle. The existing managed module selection suite passed two tests and 11 assertions; the physical proof contract suite passed five tests and 41 assertions. These use synthetic selector inputs and do not claim a real grouped product has been published.

From the repository root, while the actual official source-cut owner remains live, use its real loopback `ORIGIN`, `INSTANCE`, cut-qualified `CUT_MODULE` and physical `SOURCE_ROOT`. Obtain a verified grouped proof:

`repo tools exec --light bun -- "$T/acceptance-official-smoke.ts" "$CUT_MODULE" "$SOURCE_ROOT"`

The printed product.json is `PROOF`. Supply a completed verified prototype Space and Stdio component custody directory as `CUSTODY`, and run activation under managed capacity:

`PDF_CONNECTED_COMPONENT_CUSTODY="$CUSTODY" PDF_CONNECTED_COMPONENT_PROOF="$PROOF" PDF_CONNECTED_COMPONENT_MODULE="$CUT_MODULE" PDF_CONNECTED_SOURCE_ROOT="$SOURCE_ROOT" repo tools exec --light bun -- "$T/activate-connected-space.ts"`

Exact-cut activation uses the `browser-support:preview2` vendor publication beside that cut’s PDF module. It validates the physical managed path, artifact owner, nonempty exact inventory and stable bytes before and after the copy and before publication; reuse and reseed must match the same vendor. Default and space-only activation continue to use shared prototype vendor shims. The selected vendor, managed transpiler and actual Space/Stdio custody must be present and valid. On success it writes `connected-activation-root`. Run the connected owner with release authority, **without** carrying `PDF_CONNECTED_SOURCE_ROOT` or snapshot-source options into `run-fresh`:

`PDF_CONNECTED_COMPONENT_PROOF="$PROOF" SEMIO_BUILD_MODE=release SEMIO_REPO_SEAL=sealed SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off repo --tool=semio exec --projects=os-hub -- repo "$T/connected-pdf-owner.ts" run-fresh`

Use the completed printed connected report and adjacent two export PDFs as `CONNECTED_REPORT`. The owner retains a fresh native source cut, produces release MCP and Hub, publishes the trusted catalog, and runs two authenticated peers. These are substantial managed builds, not lightweight checks. Then run the complete single-worker official acceptance while the same serve owner and cut remain alive:

`PDF_OFFICIAL_URL="$ORIGIN" PDF_OFFICIAL_INSTANCE="$INSTANCE" PDF_OFFICIAL_CUT_MODULE="$CUT_MODULE" PDF_OFFICIAL_SOURCE_ROOT="$SOURCE_ROOT" PDF_ACCEPTANCE_STAGED_PROOF="$PROOF" PDF_ACCEPTANCE_CONNECTED_REPORT="$CONNECTED_REPORT" PDF_ACCEPTANCE_JOBS=1 repo tools exec --light bun -- "$T/acceptance.ts" gates e2e`

Require exit zero, complete stages, all checks/verdicts, both inventories and coverage in the printed report. The seven browser suites each use a 2048 MiB capacity grant and run the independent PyMuPDF/pypdf oracle; the connected join separately validates both exported PDFs and their hashes. The 165-feature matrix currently has six explicit exclusions and no declared gaps. Prototype browser, connected release and native gates have separate source provenance; retain and compare each owner receipt. A fresh cut containing the latest Details rename and Source changes is still needed for those browser laws.

## Cut vendor verification

Managed light runs `20261216T101052798Z-51606-vxew4c` and `20261216T101052799Z-51607-f4yqee` passed the vendor and cut-selector suites: five tests, 41 assertions. The shared selection cases were independently evaluated using SQLite. The vendor tests check missing and malformed manifests, wrong owner, inventory mismatch, symlinks, and source or copied-byte changes. The older `activation-reseed.test.mjs` now uses `activation-reseed-evidence.json`, a small authored synthetic roster with no live proof claim, instead of the deleted generated evidence. Managed Node run `20261216T101158342Z-56761-c8uzve` passed all six acceptance and refusal cases. The live 3083 vendor and full activation have not yet been produced or tested.

## iPhone touch acceptance

Formal e2e now runs a separate iPhone 13 emulation suite with `touch-en` and `touch-de`; the default desktop journey retains its existing steps and cannot inherit a device override. Both locales must open, edit, save and reopen the two-page PDF, and their saved files receive independent PDF-reader checks. Official runs additionally require both touch-browser delivery proofs. The touch plan and expected verdicts are in `acceptance-touch.json`; language-neutral cases and the SQLite oracle verify missing or failing locale results cannot pass. The pinned local Bun test passed 2 tests and 22 assertions, and the existing coverage suite passed 18 tests. Managed light test attempts were cancelled because the repo launcher began implementation promotion during the official build; no managed result or browser execution is claimed.

Changed ticket files: `acceptance.ts`, `acceptance-features.json`, `acceptance-host.mjs`, `acceptance-host.d.mts`, `pdf-pane-journey.ts`, `acceptance-suite.mjs`, `acceptance-suite.d.mts`, `acceptance-touch.json`, `acceptance-touch-cases.json`, and `acceptance-touch.test.ts`. Bun transpilation also checked the syntax of `acceptance.ts` and `pdf-pane-journey.ts`. The suite uses Chromium device emulation; physical iPhone execution was not performed.

## Coverage fixture refresh

`acceptance-coverage.test.mjs` now tests that historical synthetic command dispatch verdicts fail the current five Details/Source witness mappings, that all current witnesses pass, and that omitting each individual witness fails its row. The official-host fixture includes the mandatory cut module and source root and verifies that either missing value is refused; proof, instance, origin and single-worker refusals remain. Managed `repo tools exec --light bun -- test ./acceptance-coverage.test.mjs` run `20261216T151131507Z-20845-n6c72s` passed 14/14; separate touch run `20261216T151137018Z-21082-fqct38` passed 2/2 (22 assertions). An initial command without `./` was refused before execution by the runner. No browser or build was started by these tests.

## 17 December source capture and touch restoration

Staging `.t48388-55dfebd8` contains `retirement_pending` and `retirement_recipient`, both ownership callers, and lifetime-bound `step_outcome` invoked via `from_callback`; these address the three previously reported ownership compile errors at source level, pending actual compilation. The live formal runner had lost touch-suite integration while the touch feature requirement remained; restored suite, isolated device environment, touch contract and official bilingual receipt requirement in `acceptance.ts`. Managed coverage run `20261217T005113086Z-60998-6qj6fv` passed 14/14; touch run `20261217T005122885Z-61143-hntws4` passed 2/2 (22 assertions). Both used stored build generation `bb099b90377f` because live policy lacks required `attaches`; neither launched a browser.

## Relocated machine state and official cut join

`acceptance-cut.ts` now resolves the products root using repository `machinePathV1`; official smoke and acceptance use that authority, including `SEMIO_MACHINE_STATE_DIRECTORY`. Official acceptance verifies the exact managed cut, source custody, grouped receipt, independent proof and instance before choosing its browser product. Browser core delivery still hashes the supplied instance independently. The normal fallback resolves the shared product under the same machine root. The formal gate separately runs the cut contract. The SQLite-backed relocated selector regression failed first in managed run `20261217T011126750Z-76542-1k96k2`, then all six cut tests passed (44 assertions) in `20261217T011150733Z-76804-a81y4o`. No actual product or browser was launched or verified by these focused tests.

With `SEMIO_MACHINE_STATE_DIRECTORY` set, activation now obtains the product partition through the same `acceptanceProductsRootV1` resolver used by the official proof and acceptance runner. Previously the activation script selected the checkout-local `.cache/b/p/m`, which rejected a product from the relocated state directory. Existing source selection, receipt, fingerprint and vendor custody checks remain in place. The targeted source assertion failed before the change in managed run `20261217T011300516Z-77484-a7qgbg`. Managed run `20261217T011323340Z-77728-ub7me9` passed 11 tests and 85 assertions across machine-state acceptance, cut selection and vendor verification. The first aggregate invocation was refused before testing because its paths lacked the `./` prefix.
