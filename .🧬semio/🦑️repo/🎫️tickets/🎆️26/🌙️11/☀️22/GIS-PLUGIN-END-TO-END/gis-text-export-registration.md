# GIS Text Export Registration

Map and Terrain both advertised `stdio.txt` and provided exact UTF-8 DSL serializers, but neither native IO composer table registered the export. An Ajv-validated language-neutral fixture and independent Python source-route oracle failed before the repair. Each artifact now registers its own distinct `(GIS dialect, text dialect, Export)` entry using its existing serializer and the same binary bytes path used by neighboring exporters. The serializer takes the decoded native snapshot, invokes `ArtifactDsl::print_dsl`, and returns `TxtSnapshot::to_body().into_bytes()`; the existing text import accepts either the same UTF-8 bytes or text. No format ownership or native receiving checks were bypassed.

The schema/Python route law and existing IO boundary test passed (2 tests, 18 assertions); tree-sitter parsed both changed Rust files. Both native owner modules now include a law resolving the actual export key, composing a default snapshot, comparing the exact DSL bytes and round-tripping it. These native laws are uncompiled and unrun. After an admitted current-source build, select them individually:

```sh
repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-gis-gismap-gismap --lib mirror::standards::v1::subsets::any::io::component::io_registry::text_export_tests::registered_text_export_serializes_the_original_snapshot -- --exact --nocapture
repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-gis-gisterrain-relocated-engine-tests --lib mirror::standards::v1::subsets::any::io::component::io_registry::text_export_tests::registered_text_export_serializes_the_original_snapshot -- --exact --nocapture
```

Rust owner and exact selector remain subject to the first compiler/test-list verdict; no native build or current model was used here.

The subsequent component audit confirmed that composer rows also require declared composition-route capability claims. Added both exact claims and a regression that failed before those claims were added, then passed. The Map native route law now constructs the authored artifact declaration before invoking the composer. Terrain’s mirrored IO crate does not own its declaration, so the separate owner law is `repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-gis-gisterrain --lib tests::terrain_declaration_accepts_its_text_export_route -- --exact --nocapture`. These native declaration laws remain uncompiled and unrun.
