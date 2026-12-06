# TC3 Result: Test-Named Packages Reached Over Normal Dependency Edges

Read-only audit, 12/04. Scope: all `Cargo.toml` under the repo excluding ticket copies (5066 packages, 79854 normal edges parsed from `[dependencies]`, `[target.*.dependencies]`, and `[dependencies.x]` tables; `[dev-dependencies]` and `[build-dependencies]` ignored). Test-named = name contains `-tests`, `-test` (also matches `-testing`, `-test-oracle`), `fixture` or `🧪`. Production roots = non-test names matching `semio-hub*`, `*-component`, `semio-plugin*`, `semio-s-artifact-*`, `semio-s-plugin-*`. Reach counts are transitive over normal edges only.

Classes: a = dependents use production items from it (re-exports, codec, editor, viewer, schema or dialect modules); a? = only module-path or weak hits; b = helpers/doubles/fixtures only, or 0 dependent hits; b? = 0 hits, unverified. Item usage was grep-based (`<crate>::item` in dependent sources), so treat a? and b? as needing a manual read.

Caveat: the deflate crate is the proof that "test" names can hide production code. `semio-s-artifact-stdio-deflate` re-exports `contribution`, `assembly`, `io_registry` from `semio-s-artifact-stdio-deflate-tests` in its `🦀️.rs`.

## Table

| package | class | normal dependents (count + 3 examples) | production items exported / used by dependents |
|---|---|---|---|
| `semio-framework-value-testing-effect-bank` (3277 roots) | b | 2: `semio-framework-value`, `semio-s-artifact-puzzle-2d-records` | pub helpers only; 0 `ident::` hits |
| `semio-framework-job-testing-caller` (3138 roots) | b | 4: `semio-framework-job`, `semio-os-store-one-item`, `semio-s-plugin-wfc-engine-oracle` | testing caller doubles; 0 hits |
| `semio-framework-trace-memory-testing` (3138 roots) | b | 1: `semio-s-artifact-stdio-dxf-snapshot` | trace/memory test helper; 0 hits |
| `semio-framework-value-testing-allocator` (3138 roots) | b | 5: `semio-os-kernel-neural-engine-model`, `semio-plugin-original-job-ownership`, `semio-s-artifact-process-process3d-harness` | allocator test doubles; 0 hits |
| `semio-framework-value-testing-presence-retirement` (3123 roots) | b | 1: `semio-framework-value-snapshot-read` | test helper; 0 hits |
| `semio-framework-value-testing-admission` (2941 roots) | b | 4: `semio-plugin-time-travel`, `semio-s-artifact-sequence-sequence-editor`, `semio-s-fem-receiving` | admission test doubles; 0 hits |
| `semio-framework-value-clone-source-testing` (2941 roots) | b | 1: `semio-s-artifact-puzzle-2d-records` | clone-source test doubles; 0 hits |
| `semio-framework-test-fixtures` (2897 roots) | b | 260: `semio-framework-artifact-workflow-workflow-schema-laws`, `semio-framework-canvas-assets`, `semio-framework-course-schema` | fixture_text/fixture_path helpers only |
| `semio-plugin-testing-caller` (2897 roots) | b | 2: `semio-plugin-reactor-patches`, `semio-plugin-runtime-ops` | plugin test caller; 0 hits |
| `semio-plugin-testing-laws` (2887 roots) | b | 1: `semio-plugin` | law test helpers; 0 hits |
| `semio-plugin-testing-acceptance` (2887 roots) | b | 5: `semio-plugin`, `semio-s-artifact-sourcing-curation-history-close`, `semio-s-artifact-sourcing-curation-history-conflicts` | assert_* and block_on_acceptance test helpers |
| `semio-plugin-testing-instance-laws` (2887 roots) | b | 1: `semio-plugin` | law test helpers; 0 hits |
| `semio-framework-test-original-snapshot-owners` (1704 roots) | b | 1: `semio-s-wfc-sqlite-bitmap` | snapshot test owner; 0 hits |
| `semio-s-artifact-stdio-contract-testing` (1704 roots) | b | 1: `semio-s-artifact-stdio-contract` | contract test helper; 0 hits |
| `semio-s-artifact-stdio-txt-tests` (1092 roots) | a | 1: `semio-s-artifact-stdio-txt` | TxtApps, artifact, formats, ARTIFACT_DEFINITION_SCHEMA used by dependent |
| `semio-s-artifact-stdio-xml-tests` (901 roots) | a? | 2: `semio-s-artifact-stdio-xml`, `semio-s-artifact-stdio-xml-schema-2` | only standards module path used |
| `semio-s-artifact-stdio-xml-tests-2` (900 roots) | a | 1: `semio-s-artifact-stdio-xml` | editor and viewer modules used |
| `semio-s-artifact-stdio-json-tests` (800 roots) | a | 1: `semio-s-artifact-stdio-json` | native_codec, definition, formats used |
| `semio-s-artifact-stdio-deflate-tests` (733 roots) | a | 1: `semio-s-artifact-stdio-deflate` | contribution, assembly, io_registry, declaration, pilot_languages re-exported by stdio-deflate 🦀️.rs |
| `semio-s-artifact-stdio-svg-handcrafted-diff-codec-tests` (653 roots) | a | 6: `semio-s-artifact-stdio-svg`, `semio-s-artifact-stdio-svg-mut-family`, `semio-s-artifact-stdio-svg-mutations` | codec module paths (editor, viewer, examples) used |
| `semio-s-artifact-stdio-svg-tests` (652 roots) | a? | 3: `semio-s-artifact-stdio-svg`, `semio-s-artifact-stdio-svg-mut-family`, `semio-s-artifact-stdio-svg-mutations-2` | standards and viewer paths only |
| `semio-s-artifact-stdio-png-tests` (462 roots) | a | 1: `semio-s-artifact-stdio-png` | native_codecs, definition, editor, viewer used |
| `semio-s-artifact-stdio-pdf-tests` (423 roots) | a? | 10: `semio-s-artifact-stdio-pdf`, `semio-s-artifact-stdio-pdf-inferences`, `semio-s-artifact-stdio-pdf-mut-base` | viewer and standards paths only |
| `semio-s-artifact-stdio-dxf-tests` (404 roots) | a | 1: `semio-s-artifact-stdio-dxf` | io_registry, editor, viewer used |
| `semio-s-artifact-stdio-las-tests` (383 roots) | a | 2: `semio-s-artifact-stdio-las`, `semio-s-artifact-stdio-las-mutations` | editor, viewer, examples used |
| `semio-s-artifact-stdio-las-tests-2` (382 roots) | a | 1: `semio-s-artifact-stdio-las` | contribution, assembly, io_registry used |
| `semio-s-artifact-stdio-pdf-testkit` (364 roots) | b? | 6: `semio-s-artifact-stdio-pdf-mut-base-8`, `semio-s-artifact-stdio-pdf-mut-base-9`, `semio-s-artifact-stdio-pdf-mut-family-12` | one standards path only |
| `semio-s-artifact-stdio-pdf-tests-2` (364 roots) | a? | 9: `semio-s-artifact-stdio-pdf`, `semio-s-artifact-stdio-pdf-mut-base-9`, `semio-s-artifact-stdio-pdf-mut-family-12` | standards and editor paths only |
| `semio-s-artifact-stdio-gif-fixture-tests` (296 roots) | a? | 2: `semio-s-artifact-stdio-gif`, `semio-s-artifact-stdio-gif-schema-2` | standards path only |
| `semio-s-artifact-stdio-mp4-tests` (291 roots) | a | 2: `semio-s-artifact-stdio-mp4`, `semio-s-artifact-stdio-mp4-viewer` | MP4_DIALECT, STDIO_MP4_DOCUMENT_SCHEMA used |
| `semio-s-artifact-stdio-avi-codec-tests` (288 roots) | b? | 1: `semio-s-artifact-stdio-avi` | 0 hits |
| `semio-s-artifact-stdio-avi-tests` (288 roots) | a | 1: `semio-s-artifact-stdio-avi` | native_codec, STDIO_AVI_DOCUMENT_SCHEMA used |
| `semio-s-artifact-stdio-md-tests` (277 roots) | a | 1: `semio-s-artifact-stdio-md` | MD_DIALECT, native_codecs used |
| `semio-s-artifact-stdio-wav-codec-tests` (276 roots) | b? | 1: `semio-s-artifact-stdio-wav` | 0 hits |
| `semio-s-artifact-bim-model-tests` (233 roots) | a | 19: `semio-s-artifact-bim-model`, `semio-s-artifact-bim-model-bim`, `semio-s-artifact-bim-model-coordination` | bim_window_config used by dependent |
| `semio-s-artifact-bim-model-tests-2` (229 roots) | b? | 79: `semio-s-artifact-bim-model`, `semio-s-artifact-bim-model-building-elements`, `semio-s-artifact-bim-model-diff` | 79 dependents but 0 ident hits; unverified |
| `semio-plugin-interpreter-fixtures` (134 roots) | b | 1: `semio-plugin-interpreter-runtime` | 0 hits; fixture crate |
| `semio-os-store-test-support` (86 roots) | b? | 6: `semio-s-artifact-procedural-3d-editor-config`, `semio-s-artifact-procedural-3d-editor-transient`, `semio-s-artifact-procedural-3d-io-text` | 0 hits; dependents are procedural 3d editor |
| `semio-s-artifact-trinity-jack-graph-manifest-tests` (38 roots) | a? | 3: `semio-s-artifact-trinity-jack`, `semio-s-artifact-trinity-jack-inferences`, `semio-s-artifact-trinity-jack-language-service` | standards path only |
| `semio-s-artifact-gis-gismap-tests` (37 roots) | a | 3: `semio-s-artifact-gis-gismap`, `semio-s-artifact-gis-gismap-gis2d`, `semio-s-artifact-gis-gismap-gismap` | editor, host, viewer used |
| `semio-s-artifact-stdio-epw-tests` (33 roots) | b? | 1: `semio-s-artifact-stdio-epw` | 0 hits |
| `semio-s-artifact-gis-gisterrain-relocated-engine-tests` (24 roots) | a | 2: `semio-s-artifact-gis-gisterrain`, `semio-s-artifact-gis-gisterrain-editor` | editor used |
| `semio-s-artifact-architect-program-tests` (17 roots) | a? | 12: `semio-s-artifact-architect-program`, `semio-s-artifact-architect-program-architect`, `semio-s-artifact-architect-program-catalog` | standards and editor paths |
| `semio-s-artifact-puzzle-5d-tests` (15 roots) | a | 10: `semio-s-artifact-puzzle-5d`, `semio-s-artifact-puzzle-5d-catalog`, `semio-s-artifact-puzzle-5d-dispatch` | editor, host used |
| `semio-s-artifact-forms-forms-tests` (15 roots) | a? | 7: `semio-s-artifact-forms-forms`, `semio-s-artifact-forms-forms-commands`, `semio-s-artifact-forms-forms-commands-try` | editor path only |
| `semio-s-artifact-animate-presentation-tests` (10 roots) | a | 7: `semio-s-artifact-animate-presentation`, `semio-s-artifact-animate-presentation-animate`, `semio-s-artifact-animate-presentation-host` | editor, viewer, default_presentation_snapshot used |

Note: the table lists 46 test-named packages that are reached by production normal edges. Roots counts are per production root reaching the package transitively.

## Ranked: top 10 to carve first (by production roots reaching them)

1. `semio-framework-value-testing-effect-bank`, 3277 roots, b
2. `semio-framework-value-testing-allocator`, 3138 roots, b (5 dependents, e.g. `semio-os-kernel-neural-engine-model`)
3. `semio-framework-job-testing-caller`, 3138 roots, b (4 dependents, e.g. `semio-framework-job`)
4. `semio-framework-trace-memory-testing`, 3138 roots, b (1 dependent, `semio-s-artifact-stdio-dxf-snapshot`)
5. `semio-framework-value-testing-presence-retirement`, 3123 roots, b
6. `semio-framework-value-testing-admission`, 2941 roots, b (e.g. `semio-plugin-time-travel`)
7. `semio-framework-value-clone-source-testing`, 2941 roots, b (e.g. `semio-s-artifact-puzzle-2d-records`)
8. `semio-framework-test-fixtures`, 2897 roots, b (260 normal dependents, the largest fan-in)
9. `semio-plugin-testing-caller`, 2897 roots, b (e.g. `semio-plugin-runtime-ops`)
10. `semio-plugin-testing-acceptance`, 2887 roots, b (5 dependents, e.g. `semio-plugin`)

Next by roots, class a and needing a split rather than a cut: `semio-s-artifact-stdio-txt-tests` (1092), `semio-s-artifact-stdio-xml-tests` (901), `semio-s-artifact-stdio-deflate-tests` (733), `semio-s-artifact-stdio-las-tests` (383), `semio-s-artifact-stdio-pdf-tests-2` (364).
