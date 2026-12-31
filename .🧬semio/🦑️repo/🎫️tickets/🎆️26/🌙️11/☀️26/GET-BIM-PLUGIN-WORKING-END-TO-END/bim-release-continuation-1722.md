# Exact BIM release continuation

The local Pages checkout is `/Users/ueli/Documents/bim.semio-tech.com`. It remains at release descriptor SHA-256 `4064e1a5e144c07498fbaa7794eed5c209fbae519c459a2f0e556d3738a1d17a`. The rehearsal uses a separate disposable checkout.

## Native source

The running resolver `20261230T160755434Z-88724-v4z5k0` must produce `🗑️generated/anw/stage.json`. Its linked watcher `20261230T161000923Z-93799-s0avhu` then runs the frozen lock verifier. Confirm the full lock group, its exact output and the review before taking the dynamic report and review digests from the verified result. The source receipt is `🗑️generated/anw-source.json`, SHA-256 `6f733090ecfaac5e3da21aeb6ecb79dfd030d2ddbdd480d51d8a706bdc547eaf`.

The exact `landStageReceiptV1` readback in `20261230T172215925Z-85681-zrzmxe` verified the three additional selections needed by `bim-candidate-assembly.ts --capture`.

| Stage | Files | Receipt |
| --- | ---: | --- |
| Preview | 12 | `5caf447622c3d7a9af5950e80bb6f2a64107b26ed11483c9ef440061f98f2d01` |
| Raw export | 7 | `725b86116cd4d356cf83ade3930fafcd55ff412924fec694d23027c7d5743044` |
| Compiler source | 4 | `04e9dc162302938e9ac5c8cece7677aa3c576c85abf07ed7ed43d70dddf82c6f` |

Pass the source receipt path and pin, completed lock report pin, exact review pin, and these three receipt pins in table order. The assembler includes `rff` and `ime` itself. The source handoff applies each reviewed layer using its exact parent receipt and checksum. The same pinned baseline link restoration runs in base assembly and both overlay captures.

| Layer | Reviewed source | SHA-256 |
| --- | --- | --- |
| Neutral Sheet and renderer | `🗑️generated/sheet-draft-1625.json` | `dc1761f0bd0d5089b86dd94728fcf68555a7ece1ac9e96af2842c49451144190` |
| DXF Cargo and source | `bim-dxf-cargo-layer-review-1739.json` | `38d87b46035973542d38d176f89002d425bda2b65c4bc69f1dbeeca60bcde91c` |
| Mounted DXF cancellation tests | `🗑️generated/bim-dxf-mounted-cancel-merged.json` | `5085a8a753f3f753ebcfa507e07786674d0b0abf695e197bf63c4b97ba40bee0` |
| Bounded DXF inflater history | `bim-dxf-history-limit-layer-review.json` | `4d39a87f5812d2426efb37bd50e79c9152bf854fd1d4bbeb7e5790661dc8e8f3` |
| IFC header preview | `bim-ifc-header-preview-shared-layer-review.json` | `05de44f1cfbe59f43c276d63a2b255440242567bc73f2980b1b4b14d188615e5` |
| Release tooling | `bim-tooling-projection-layer-review.json` | `10f5275846425c085f3ee5bef638380b7cbfa02c17a6bf95c9f36244bb6b310b` |

The native verifier emits `🗑️generated/bim-lock-verification-frozen-anw-pre-landing.json` only for an accepted group. Use `bim-candidate-source-run.ts` with the frozen source, accepted report and approved review SHA-256 pins to assemble and apply all layers in a resumable sequence. The final output is `🗑️generated/bim-candidate-source-release.json`. A pending report cannot enter this sequence.

The verifier and assembler both bind the exact terminal native resolver record, full published stage result and reviewed workspace inventory. The mounted cancellation native gate uses the final candidate source and the [governed test command](bim-dxf-gate-admission-1905.md).

Run `bim-candidate-evidence.ts FINAL_SOURCE_RECEIPT_SHA256` after the source handoff. It verifies both reviewed Pages descriptors, resumes the guarded native build and packaging from source-keyed receipts, and runs the mounted DXF test, full browser acceptance, renderer speed gate and two-cohort upgrade gate. Use `bim-candidate-artifacts.ts FINAL_SOURCE_RECEIPT_SHA256` for the limited artifact handoff. Its native build child is `bim-candidate-build.ts`. It provisions the candidate-specific dependency generation, holds the issued planned inputs, funds and materializes the provider closure, and verifies the bound build lane against the immutable source ledger before and after the child. It records compiler provenance and the rendered store receipt. Packaging reopens the kept private workspace under the same dependency custody and verifies it around the raw export. Preserve the exact build and source pair through all browser and publication gates. The production provisioning and native build remain pending.

## Candidate gates

Use the verified candidate package to run full English and German browser acceptance and collect exact screenshots. The current harness includes 85 files at SHA-256 `05d9d2012e0acd11c1929dfde0c5c07b190eefdcb01c3680dd192e764c8fb18d`, readback `20261230T192259014Z-33506-o8tc8y`. It authenticates the immutable candidate cut and uses the separately [issued retained runtime](bim-browser-retained-runtime-1821.md) for executable dependencies. Speed and [historical upgrades](bim-upgrade-suite-custody-1705.md) consume the browser proof and the same suite identity. Visually inspect each actual screenshot against its individual prompt and record an honest reviewer name. Publish a pass verdict only when all checks pass.

The evidence runner returns a pending review receipt and its SHA-256. The release reviewer inspects the exact screenshots and writes `{reviewer, approvals}` as a pinned JSON file inside `🗑️generated`. Run `bim-candidate-visual-review.ts REVIEW_PATH REVIEW_PIN APPROVALS_PATH APPROVALS_PIN` to validate and publish that explicit verdict. Run `bim-pages-promotion.ts REVIEW_PATH REVIEW_PIN VISUAL_PATH VISUAL_PIN --check` to verify the exact package, mounted native test, browser, visual, speed and both upgrade cohort proofs against the Pages destination. Run the same command with `--apply` to repeat validation and install. The synthetic installer has already verified refusal of invalid reissued PNG evidence and interrupted state handling. The real Pages install remains pending.

## Installer CLI

Use `pages-install.ts CANDIDATE CHECKOUT BASELINE BASELINE_SHA256 RECEIPT_SHA256 --plan` only for the non-mutating candidate and checkout inventory plan. For the complete pre-install gate, use `--check EVIDENCE_JSON EVIDENCE_SHA256 GUARDED_BUILD_JSON GUARDED_BUILD_SHA256` after those five positional arguments. `--apply` requires the same four acceptance arguments and repeats the gate before publication. A successful plan alone does not verify acceptance.
