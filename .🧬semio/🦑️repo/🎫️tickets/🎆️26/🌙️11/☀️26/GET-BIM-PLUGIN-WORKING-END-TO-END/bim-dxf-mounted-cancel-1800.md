# Mounted DXF cancellation test draft

The optional additive layer bim-dxf-mounted-cancel-draft.json has SHA-256 a9bf516b697c1f056eccba497609db1e7d0cc8821e5cc188e5d76619a570165b. It layers on the preceding-chain command test object 276f81b2869777199e226c073548fc48d77198b5ba552143485c31e314178109 and replaces it with 786e55fe51b952364898b890f95a3543992e7bf7b21b6cf5abf53da8d36f7f08. Its two new language-neutral fixture/schema objects are listed in that draft and stored under 🗑️generated/sheet-objects. The 1739 review and shared source are unchanged.

The new async test mounted_dxf_reference_progress_can_cancel_and_retire uses the existing house sheet, the visible underlay drawing fixture, SheetsExportWork, and the same cancelled_at helper as the mounted PDF/PNG test. It cancels after two and eight observed DXF-reference progress reports. The helper uses OriginalJobFixtureCaller, checks cancellation cannot return a download, closes the retained work, checks terminal emptiness, and retires the projection. These are assertions authored for the future native run, not results from an executed mounted job. The observed stage does not prove a specific loading or replay state is active, and a passing test would not establish physically bounded cancellation or per-turn allocation accounting.

Run 20261230T180034396Z-94599-rsljmv validated the neutral fixture against its 2020-12 JSON schema with AJV, checked the stage/cut selection with Lodash, verified pinned object hashes and exact additive source, parsed the new Rust source, matched its reference-stage string against 1739, and confirmed the selected fixture contains a visible storey drawing. This is structural/oracle evidence only. The actual Rust macro expansion, native compilation, mounted execution, and capacity-limited retirement have not run.

The mirror package is semio-s-artifact-bim-model-families-tests, module editor::bim::commands::export_sheets::tests, with SVG testkit and async test macro dev dependencies. Once the candidate root is published and this optional layer is composed there, run through repo Cargo ingress using its verified BIM-model workspace manifest and filter:

```sh
SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- test --manifest-path '<ROOT>/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.toml' -p semio-s-artifact-bim-model-families-tests --lib 'editor::bim::commands::export_sheets::tests::mounted_dxf_reference_progress_can_cancel_and_retire'
```

Require the test to be reported as executed, not zero tests. The future candidate root and this layer's composition have not been verified.
