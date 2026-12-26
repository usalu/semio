# Unit tests of the merged plugins on the fleet (25 December, reading only, nothing run)

Counted in the view at 03:55 with `fleet-unit-tests.py`; tests are counted in the source, so features and platform conditions can change the number. "Unknown" is measured against the root and hub lock files of `design-b-guest`.

| Plugin | Runs in hub or root | Runs in its own workspace | Only other versions of known packages | Really new packages |
|---|---|---|---|---|
| `forms` | 2 tests in 1 crates | – | – | 412 tests in 16 crates |
| `lowpoly` | 21 tests in 2 crates | – | 8 tests in 1 crates | 596 tests in 15 crates |
| `playbook` | – | – | – | 177 tests in 7 crates |
| `cad` | 75 tests in 5 crates | – | 476 tests in 17 crates | 320 tests in 4 crates |
| `wfc` | 10 tests in 1 crates | 1112 tests in 25 crates | – | 1591 tests in 26 crates |
| `trinity` | 15 tests in 2 crates | 12 tests in 1 crates | 17 tests in 2 crates | 268 tests in 12 crates |
| `layout` | 81 tests in 8 crates | 630 tests in 28 crates | – | 665 tests in 16 crates |
| `remodel` | 155 tests in 6 crates | 355 tests in 14 crates | – | 630 tests in 24 crates |
| `raster` | – | 10 tests in 3 crates | 524 tests in 33 crates | 265 tests in 12 crates |
| `gis` | – | – | – | 743 tests in 22 crates |
| `shooting` | – | – | – | 467 tests in 10 crates |

Tests in all: 9661. Can run now: 2478. After aligning lock versions: 1025 more. Need new packages: 6134.

## Requests that can run now

- `🌎️hub`: 25 crates, 359 tests: `semio-s-artifact-forms-forms-commands-exchange`, `semio-s-artifact-lowpoly-lowpoly-view`, `semio-s-artifact-lowpoly-lowpoly-kit`, `semio-s-artifact-cad-cad-play`, `semio-s-artifact-cad-cad-transformation`, `semio-s-artifact-cad-cad-kit`, `semio-s-artifact-cad-cad-commands`, `semio-s-artifact-cad-cad-picking`, `semio-s-artifact-wfc-3d-slot-connections`, `semio-s-artifact-trinity-jack-semio-content`, `semio-s-trinity-port-graph-rewriting`, `semio-s-artifact-layout-card-registry`, `semio-s-artifact-layout-card`, `semio-s-artifact-layout-card-text`, `semio-s-artifact-layout-card-shape`, `semio-s-artifact-layout-card-model`, `semio-s-artifact-layout-card-vector`, `semio-s-artifact-layout-card-image`, `semio-s-artifact-layout-card-host`, `semio-s-artifact-remodel-remodeling-algebra`, `semio-s-artifact-remodel-remodeling-spatial`, `semio-s-artifact-remodel-remodeling-lie`, `semio-s-artifact-remodel-remodeling-optimize`, `semio-s-artifact-remodel-remodeling-cmd-ingest`, `semio-s-artifact-remodel-remodeling-video-h264`
- `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap`: 8 crates, 280 tests: `semio-s-artifact-wfc-bitmap-snapshot`, `semio-s-artifact-wfc-bitmap-mut-family`, `semio-s-artifact-wfc-bitmap-tests-shrinks-output-pin`, `semio-s-artifact-wfc-bitmap-mut-family-2`, `semio-s-artifact-wfc-bitmap-schema`, `semio-s-artifact-wfc-bitmap-inferences`, `semio-s-artifact-wfc-bitmap-fill`, `semio-s-artifact-wfc-bitmap-pin-solution`
- `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d`: 5 crates, 299 tests: `semio-s-artifact-wfc-2d-mutations`, `semio-s-artifact-wfc-2d-pin-slot`, `semio-s-artifact-wfc-2d-diff`, `semio-s-artifact-wfc-2d-schema`, `semio-s-artifact-wfc-2d-inferences`
- `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d`: 5 crates, 190 tests: `semio-s-artifact-wfc-grid2d-snapshot`, `semio-s-artifact-wfc-grid2d-create-tile`, `semio-s-artifact-wfc-grid2d-diff`, `semio-s-artifact-wfc-grid2d-schema`, `semio-s-artifact-wfc-grid2d-inferences`
- `✏️s/🔌️plugins/🀄️wfc`: 7 crates, 343 tests: `semio-s-plugin-wfc-engine-lattice`, `semio-s-plugin-wfc-engine-job`, `semio-s-plugin-wfc-engine-oracle`, `semio-s-plugin-wfc-engine-solve`, `semio-s-plugin-wfc-engine-kernel`, `semio-s-plugin-wfc-engine-foundation`, `semio-s-plugin-wfc-engine`
- `✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack`: 1 crates, 12 tests: `semio-s-artifact-trinity-jack-lsp`
- `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout`: 28 crates, 630 tests: `semio-s-artifact-layout-drawing-composition`, `semio-s-artifact-layout-original-body`, `semio-s-artifact-layout-layout-io-step-background-geometry`, `semio-s-artifact-layout-layout-sqlite-member-tests`, `semio-s-artifact-layout-layout-model-validation-tests`, `semio-s-artifact-layout-layout-model-tests`, `semio-s-artifact-layout-layout-mutations-content-tests-2`, `semio-s-artifact-layout-layout-mutations-frames-tests-2`, `semio-s-artifact-layout-layout-mutations-frames-tests-1`, `semio-s-artifact-layout-layout-mutations-frames`, `semio-s-artifact-layout-layout-mutations`, `semio-s-artifact-layout-layout-mutations-decisions`, `semio-s-artifact-layout-layout-diff`, `semio-s-artifact-layout-layout-diff-plan`, `semio-s-artifact-layout-layout-model`, `semio-s-artifact-layout-layout-viewer`, `semio-s-artifact-layout-layout-editor-commands-4`, `semio-s-artifact-layout-layout-editor-commands-2`, `semio-s-artifact-layout-layout-editor-page-command`, `semio-s-artifact-layout-layout-clipboard-job`, `semio-s-artifact-layout-layout-clipboard-wire`, `semio-s-artifact-layout-layout-import-work`, `semio-s-artifact-layout-layout-text-engine`, `semio-s-artifact-layout-layout-metadata-index`, `semio-s-artifact-layout-layout-engine-flow-tests`, `semio-s-artifact-layout-layout-engine`, `semio-s-artifact-layout-layout-engine-json`, `semio-s-artifact-layout-layout-engine-export-primitives`
- `✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling`: 14 crates, 355 tests: `semio-s-artifact-remodel-remodeling-model`, `semio-s-artifact-remodel-remodeling-signal`, `semio-s-artifact-remodel-remodeling-model-diff`, `semio-s-artifact-remodel-remodeling-schema`, `semio-s-artifact-remodel-remodeling-mesh`, `semio-s-artifact-remodel-remodeling-video`, `semio-s-artifact-remodel-remodeling-sfm`, `semio-s-artifact-remodel-remodeling-motion`, `semio-s-artifact-remodel-remodeling-geo`, `semio-s-artifact-remodel-remodeling-camera`, `semio-s-artifact-remodel-remodeling-images`, `semio-s-artifact-remodel-remodeling-feature`, `semio-s-artifact-remodel-remodeling-reconstruct`, `semio-s-artifact-remodel-remodeling-dense`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster`: 3 crates, 10 tests: `semio-s-artifact-raster-raster-content-render`, `semio-s-artifact-raster-raster-content`, `semio-s-artifact-raster-raster-selection`

## Really new packages (99)

Loading them on a worker is the user's decision.

- `Inflector 0.11.4`: cad, layout
- `aes 0.9.3`: layout
- `aes 0.9.4`: gis, playbook, raster, wfc
- `atoi_simd 0.18.1`: forms
- `bitvec 1.1.1`: remodel
- `block-padding 0.4.2`: gis, layout, playbook, raster, wfc
- `bytecount 0.6.9`: cad, gis, lowpoly, remodel, wfc
- `calamine 0.36.1`: forms
- `camino 1.2.6`: cad, gis, lowpoly, remodel, wfc
- `cargo-platform 0.1.9`: cad, gis, lowpoly, remodel, wfc
- `cargo_metadata 0.14.2`: cad, gis, lowpoly, remodel, wfc
- `caseless 0.2.2`: playbook
- `cbc 0.2.1`: gis, layout, playbook, raster, wfc
- `cipher 0.5.2`: gis, layout
- `cipher 0.5.3`: playbook, raster, wfc
- `codepage 0.1.3`: forms
- `comrak 0.54.0`: playbook
- `const-oid 0.10.2`: layout
- `const-oid 0.10.3`: gis, playbook, raster, wfc
- `convert_case 0.4.0`: cad, layout
- `cpubits 0.1.1`: gis, layout, playbook, raster, wfc
- `debug_unsafe 0.1.4`: forms
- `derive-new 0.5.9`: cad, layout
- `derive_more 0.99.20`: cad, layout
- `dxf 0.6.2`: cad, gis, lowpoly, remodel, wfc
- `ecb 0.2.1`: gis, layout, playbook, raster, wfc
- `entities 1.0.1`: playbook
- `enum_primitive 0.1.1`: cad, gis, lowpoly, remodel, wfc
- `error-chain 0.12.4`: cad, gis, lowpoly, remodel, wfc
- `fast-float2 0.2.4`: forms
- `fdg-sim 0.9.1`: trinity
- `finl_unicode 1.5.1`: playbook
- `funty 2.0.0`: remodel
- `geojson 1.0.0`: gis
- `glam 0.21.3`: trinity
- `glob 0.3.4`: cad, gis, lowpoly, remodel, wfc
- `gltf 1.4.1`: cad, gis, lowpoly, remodel, wfc
- `gltf-derive 1.4.1`: cad, gis, lowpoly, remodel, wfc
- `gltf-json 1.4.1`: cad, gis, lowpoly, remodel, wfc
- `html5ever 0.39.0`: playbook
- `hybrid-array 0.4.15`: gis, layout
- `hybrid-array 0.4.16`: playbook, raster, wfc
- `iana-time-zone 0.1.65`: cad, gis, lowpoly, playbook, remodel, wfc
- `iana-time-zone-haiku 0.1.2`: cad, gis, lowpoly, playbook, remodel, wfc
- `inflections 1.1.1`: cad, gis, lowpoly, remodel, wfc
- `inout 0.2.2`: layout
- `inout 0.2.6`: gis, playbook, raster, wfc
- `jetscii 0.5.3`: playbook
- `jiff 0.2.46`: playbook, wfc
- `jiff-core 0.1.8`: playbook, wfc
- `jiff-static 0.2.46`: playbook, wfc
- `jiff-tzdb 0.1.10`: playbook, wfc
- `jiff-tzdb-platform 0.1.3`: playbook, wfc
- `las 0.11.3`: lowpoly, remodel
- `las 0.9.11`: gis
- `lazy_static 1.5.0`: gis, lowpoly
- `lazy_static 1.5.1`: cad, layout, remodel, wfc
- `lopdf 0.44.0`: gis, layout, playbook, raster, wfc
- `markup5ever 0.39.0`: playbook
- `markup5ever_rcdom 0.39.0+unofficial`: playbook
- `minimal-lexical 0.2.1`: cad, layout
- `new_debug_unreachable 1.0.6`: playbook
- `nom 7.1.3`: cad, layout
- `nom 8.0.0`: gis, layout, playbook, raster, wfc
- `num 0.4.3`: cad, gis, lowpoly, remodel, wfc
- `num-complex 0.4.6`: cad, gis, lowpoly, remodel, wfc
- `num-iter 0.1.46`: cad, gis, lowpoly, remodel, wfc
- `num-rational 0.4.2`: cad, gis, lowpoly, remodel, wfc
- `pdf-writer 0.15.0`: layout
- `peg 0.6.3`: cad, gis, lowpoly, remodel, wfc
- `peg-macros 0.6.3`: cad, gis, lowpoly, remodel, wfc
- `peg-runtime 0.6.3`: cad, gis, lowpoly, remodel, wfc
- `ply-rs 0.1.3`: cad, gis, lowpoly, remodel, wfc
- `precomputed-hash 0.1.1`: playbook
- `proc-macro-error 1.0.4`: cad, layout
- `proc-macro-error-attr 1.0.4`: cad, layout
- `pulldown-cmark 0.9.6`: cad, gis, lowpoly, remodel, wfc
- `quad-rand 0.2.3`: trinity
- `radium 0.7.0`: remodel
- `rangemap 1.10.0`: playbook, raster, wfc
- `rangemap 1.8.0`: layout
- `rangemap 1.9.0`: gis
- `ruststep 0.4.0`: cad, layout
- `ruststep-derive 0.4.0`: cad, layout
- `skeptic 0.13.7`: cad, gis, lowpoly, remodel, wfc
- `stl_io 0.8.6`: cad, gis, lowpoly, remodel, wfc
- `string_cache 0.9.0`: playbook
- `string_cache_codegen 0.6.1`: playbook
- `tap 1.0.1`: remodel
- `tendril 0.5.1`: playbook
- `tobj 4.0.5`: cad, gis, lowpoly, remodel, wfc
- `typed-path 0.12.3`: forms
- `unicase 2.10.0`: cad, gis, lowpoly, remodel, wfc
- `utf_types 1.0.0`: cad
- `wasip3 0.4.0+wasi-0.3.0-rc-2026-01-06`: forms, playbook, shooting, trinity
- `web_atoms 0.2.6`: playbook
- `wyz 0.5.1`: remodel
- `xml5ever 0.39.0`: playbook
- `xmltree 0.9.0`: cad, gis, lowpoly, remodel, wfc
