# Editor unit-test source ownership: first detached split

Status: detached, not type-checked or executed. `editor-test-owner-first.patch` modifies only two existing test sources. `editor-test-owner-first.ts` regenerates it from exact preimages, checks test-body identity, parses both Rust postimages, creates an input-pinned managed patch-stage descriptor and invokes the real stage reader. Run 20261230T081433870Z-31760-yyhfho passed; patch SHA-256 `4d786f9b1c785dc8475fdb69c819b740187156040fcd84603ea931ec681c7fe3`. Both Cargo manifests, the two real crate roots and the existing integration test are pinned. No manifest, runtime API, feature, dependency, test body or live source was changed.

The editor unit module and existing named `natural_file_law` integration target contain byte-identical bodies for `open_file_offers_epjson_and_gbxml_beside_idf` and `natural_epjson_and_gbxml_files_open_and_a_generic_xml_file_is_refused_whole`. Both use the same public EnergyModelEditor and ArtifactEditor; their relative fixture paths resolve from directories at the same depth. The patch removes only the duplicate unit copies. It moves `the_open_file_notice_names_each_entry_with_its_reason_in_both_languages` to the already-mounted file-transfer crate unit tests, changing only the path from the editor's private reexport to `crate::natural_file::report_notice`. That is the same existing public function owned by file-transfer. The generator verifies the original body is recovered exactly after reversing that path change. No test is disabled or replaced.

The static source-closure preflight uses the repository's Rust closure reader, default features and explicit wasm production/macOS test cfg; it is not Cargo's actual unified graph. Before → after, bytes / active lines:

- Editor production: 236,188 / 3,179 → unchanged, below 262,144 / 4,000.
- Editor unit tests: 401,126 / 5,565 → 398,881 / 5,540, still over both limits by 136,737 bytes and 1,540 lines.
- Existing `natural_file_law` target: 3,064 / 43 → unchanged, within limits.
- File-transfer production: 25,507 / 388 → unchanged, within limits.
- File-transfer unit tests: 42,061 / 669 → 42,786 / 678, within limits.

The first split therefore demonstrates admissible receiving owners but **does not solve** the editor library unit closure. Source admission cannot substitute for executing the native tests.

## Remaining exact boundary

The current editor root mounts one private `tests` module, whose root uses `super::*` and textually includes seven large law files into the same scope. The two largest are inspector/verb laws at 46,232 bytes / 666 active lines and dispatch/scrub/run laws at 43,962 / 578; definition/vocabulary is 19,777 / 299 and host/merge/recolour 17,337 / 258. These figures are selected closure measurements from run 20261230T081051191Z-84954-v4yd9j; macro-generated tests are additional semantic entries, not counted as separate files here.

The includes share private helpers across those files. In particular `snapshot_of`, `populated_model`, `definition` and `applied` come from definition laws; `dispatchable_app`, history and simulation helpers come from dispatch laws; inspector helpers feed the host and weather laws. The actual pure `reduce` is `pub(super)` in `reduce-and-helpers` and is called by inspector, definition, weather and multi-edit tests. Other laws directly inspect the private retained-command factory/extent and example-row helpers. A plain move to an integration target cannot resolve these private names, while copying the entire production module tree plus a large law file into a fresh test root would itself exceed the same limits.

The next coherent architectural step is to separate the shared **test-only** fixtures and action helpers from the individual law bodies, then give each law a named existing or new test owner that reaches the real production operation through an explicitly owned public domain boundary (or a crate-root test harness that retains private access without duplicating an over-limit closure). The pure reducer, retained factory/extent and example helpers require an explicit design decision at their actual owners; exposing only a test shim, disabling tests with required features, raising limits, or silently substituting a different execution path would not preserve the current laws. Large law files must also be divided into bounded subowners; copying one unchanged 46 KB file next to the 236 KB production closure cannot admit. Exact minimal public exports and per-target source bounds remain unproven until those ownership changes are designed and type-checked.

Focused existing selectors, not run:

- `semio-s-artifact-energy-model-editor --test natural_file_law open_file_offers_epjson_and_gbxml_beside_idf`.
- `semio-s-artifact-energy-model-editor --test natural_file_law natural_epjson_and_gbxml_files_open_and_a_generic_xml_file_is_refused_whole`.
- `semio-s-artifact-energy-model-editor-file-transfer --lib tests::the_open_file_notice_names_each_entry_with_its_reason_in_both_languages`.

The separate detached gbXML door-disposition patch edits both touched test files and the pinned integration owner. It must be deliberately rebased or composed with this split; neither descriptor should overwrite the other's postimage.
