# 1739 native test targets

Scope is 1739 review SHA-256 38d87b46035973542d38d176f89002d425bda2b65c4bc69f1dbeeca60bcde91c and the staged preceding chain. No final held candidate source root exists yet. The future bim-candidate-source-1739.json must first publish and verify its origin, root and digest; none of the commands below has been run against that future root.

For the three inline SheetVectors tests, execute the repository Cargo ingress against the verified candidate's BIM model workspace manifest. Substitute the absolute published root for <ROOT>, preserving the single-quoted Unicode path:

```sh
SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- test --manifest-path '<ROOT>/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.toml' -p semio-s-artifact-bim-model-sheets --lib 'standards::v1::subsets::any::io::export::sheets::vectors::tests::'
```

The expected test names under that prefix are placed_references_yield_and_reuse_the_printed_visibility_and_transform, reference_and_layer_snapshots_are_reused_across_turns, and dash_flags_match_the_general_paint_pattern. Require all three to appear as executed; a successful command with zero selected tests is not evidence. The first includes the retire.json reference-cleanup vectors; the third reads dash-noalloc.json and compares the existing general dash function. Both are located beside vectors/🦀️.rs in the 1739 object overlay. The dash schema is dash-noalloc.schema.json (2020-12); its fixture was independently validated by AJV in run 20261230T173629430Z-24625-r2g45c. The discovery.json/schema pair is included in 1739 and exercised by the isolated discovery proof, but the staged native SheetVectors tests do not read that fixture. The sheets crate has serde_json in dev-dependencies.

To exercise the existing DXF output reference test in its owning crate use the same verified manifest and ingress with `-p semio-s-artifact-bim-model-sheets-dxf --lib vector_references_print_in_the_viewport_crop_and_their_own_dxf_layer`. The neutral font/codec cursor tests belong to semio-s-artifact-bim-model-underlay-kit and mixed replay/loading tests to semio-s-artifact-bim-model-svg; testing the sheets-dxf package alone does not run those dependencies' unit tests.

The preceding-chain commands test object 276f81b2869777199e226c073548fc48d77198b5ba552143485c31e314178109 has cancelling_drops_the_pages_and_the_fraction_grows_with_the_work, but this uses a PDF SheetsJob, advance_cold and cancel_cold. It does not exercise mounted SheetsExportWork, DXF reference progress, cancellation while chunk loading/replay owns memory, or controlled retirement on those paths. No test matching that mounted DXF behavior exists in that staged command test object. A cargo command cannot establish that missing coverage; it requires authoring an actual mounted progress/cancel test and running the families-tests package after the held candidate is composed. A future families-tests run of the existing cold PDF test is not a substitute.

The repo test-file dry-run on the live source did not return promptly and was stopped, so no claim is made that file routing or candidate availability was verified by it. The model workspace, package names, source module path, test names, and manifest arguments were checked from the staged sources and repo cargo --help; the specific execution against the future root still requires native validation.

The commands test file is mounted by semio-s-artifact-bim-model-families-tests at editor::bim::commands::export_sheets::tests, not the commands library package. That file also contains the mounted async PDF/PNG cancellation test a_pdf_cancelled_inside_an_underlay_picture_leaves_nothing_open; the original description above concerns the absence of a mounted DXF test specifically.
