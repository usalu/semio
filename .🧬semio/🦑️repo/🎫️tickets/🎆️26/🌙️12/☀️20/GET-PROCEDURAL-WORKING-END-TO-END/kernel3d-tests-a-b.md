# 🧪️ Native tests of stack A plus stack B: one merged order

Merged from `generation3d-next/TESTS-A.md`, `generation3d-next/TESTS-B.md` and `native-tests-2d.md` (2D part of A). Stack A is applied live; stack B is not (`generation3d-next/apply-b.sh`). Package names and workspaces were checked against the live tree overlaid with all B patches. Nothing was compiled, run or queued.

## Before step 1

1. From the repo root (`T` = this ticket folder): `sh "$T/generation3d-next/apply-b.sh" --check`, then without `--check`.
2. No workspace member is added any more: the content crate is dropped (byte files of g1-m21 are used).
3. `"$T/refresh-locks.sh" <minutes since apply, with margin>` (`bridge-crates.py` first if another machine's crate is missing; new dev-dependency `dxf 0.6` needs network).
4. Before the test steps with descriptor or packaged-component laws: `repo run workspace:components --output=stream -- describe flow-extension-brep flow-extension-draw procedural --profile prototype`, plus the repackaging of `flow-extension-list-rust` and `flow-extension-bim-rust` (`repo run @semio-tech/<name>:package`).
5. The runner: `python3 "$T/one-local-cargo.py" run`.

```sh
J="$T/one-local-cargo.py"   # each call prints a job number; python3 "$J" wait <number>
```

## Phase 1: compile checks of B

**1** check `🧰️framework`, 25 crate(s)
```sh
python3 "$J" check "🧰️framework" -p semio-framework-3d-brep-curve -p semio-framework-3d-brep-curve-tests -p semio-framework-3d-brep-surface -p semio-framework-3d-brep-intersect-tests -p semio-framework-3d-brep-queries -p semio-framework-3d-brep-queries-location -p semio-framework-3d-brep-queries-tests -p semio-framework-3d-brep-construction-unit-tests -p semio-framework-3d-brep-boolean-unit-tests -p semio-framework-3d-brep-analysis -p semio-framework-3d-brep-boolean -p semio-framework-3d-brep-boolean-stitch -p semio-framework-3d-brep-representation -p semio-framework-3d-brep-arena -p semio-framework-3d-brep-construction -p semio-framework-3d-brep-construction-editors -p semio-framework-3d-brep-engine -p semio-framework-3d-brep-engine-session -p semio-framework-3d-brep-engine-tests -p semio-framework-expression -p semio-framework-value-control-physical -p semio-framework-diagnostic -p semio-framework-kernel -p semio-framework-value-paged-list -p semio-framework-replication-history-index --tests
```

**2** check `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep`, 6 crate(s)
```sh
python3 "$J" check "✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep" -p semio-s-plugin-flow-brep-original-jobs -p semio-s-plugin-flow-brep-mesh -p semio-s-plugin-flow-brep-modelling -p semio-s-plugin-flow-brep-operators -p semio-s-plugin-flow-brep -p semio-s-plugin-flow-brep-tests --tests
```

**3** check `.`, 11 crate(s)
```sh
python3 "$J" check . -p semio-os-kernel-neural-engine-model -p semio-os-kernel-neural-engine-registry -p semio-os-flow-drawing -p semio-os-flow-preview -p semio-plugin-extension -p semio-plugin-tests-06-2 -p semio-plugin -p semio-os-flow -p semio-renderer-wgpu-program-bridge -p semio-framework-artifact-playbook-playbook --tests --features semio-plugin/artifact-app-testing,semio-plugin/original-actor-context-testing,semio-plugin/reserved-producer-testing
```

**4** check `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖋️dxf`, 1 crate(s)
```sh
python3 "$J" check "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖋️dxf" -p semio-s-artifact-stdio-dxf-snapshot --tests
```

**5** check `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎨️svg`, 3 crate(s)
```sh
python3 "$J" check "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎨️svg" -p semio-s-artifact-stdio-svg-snapshot -p semio-s-artifact-stdio-svg-handcrafted-diff-codec-tests -p semio-s-artifact-stdio-svg-schema --tests
```

**6** check `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg`, 3 crate(s)
```sh
python3 "$J" check "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg" -p semio-s-artifact-stdio-dwg-geometry -p semio-s-artifact-stdio-dwg-snapshot-drawing -p semio-s-artifact-stdio-dwg-write --tests
```

**7** check `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw`, 1 crate(s)
```sh
python3 "$J" check "✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw" -p semio-s-plugin-flow-draw --tests
```

**8** check `✏️s/🔌️plugins/🌀️procedural/🫀️foundation`, 4 crate(s)
```sh
python3 "$J" check "✏️s/🔌️plugins/🌀️procedural/🫀️foundation" -p semio-s-procedural-core-generation-sqlite -p semio-s-procedural-core-generation-sqlite-native -p semio-s-procedural-core-graph-authoring -p semio-s-artifact-procedural-retained-source --tests
```

**9** check `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio`, 4 crate(s)
```sh
python3 "$J" check "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio" -p semio-s-artifact-stdio-semio-drawing-import -p semio-s-artifact-stdio-semio-drawing-export -p semio-s-artifact-stdio-semio-cad-export -p semio-s-artifact-stdio-semio-drawing --tests
```

**10** check `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap`, 3 crate(s)
```sh
python3 "$J" check "✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap" -p semio-s-artifact-gis-gismap-mutations -p semio-s-artifact-gis-gismap-gismap -p semio-s-artifact-gis-gismap-tests --tests
```

**11** check `✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note`, 1 crate(s)
```sh
python3 "$J" check "✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note" -p semio-s-artifact-note-note-v1 --tests
```

**12** check `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster`, 1 crate(s)
```sh
python3 "$J" check "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster" -p semio-s-artifact-raster-raster-io-formats --tests
```

**13** check `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d`, 20 crate(s)
```sh
python3 "$J" check "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d" -p semio-s-artifact-procedural-2d-model -p semio-s-artifact-procedural-2d-mut-document -p semio-s-artifact-procedural-2d-preview-eval -p semio-s-artifact-procedural-2d-mutations -p semio-s-artifact-procedural-2d-retained-provisional -p semio-s-artifact-procedural-2d-examples -p semio-s-artifact-procedural-2d-io-text -p semio-s-artifact-procedural-2d-io-binary -p semio-s-artifact-procedural-2d-mode-edit -p semio-s-artifact-procedural-2d-mode-generate -p semio-s-artifact-procedural-2d-host -p semio-s-artifact-procedural-2d-node-graph-edit -p semio-s-artifact-procedural-2d-editor-commands -p semio-s-artifact-procedural-2d-io -p semio-s-artifact-procedural-2d-svg-publication -p semio-s-artifact-procedural-2d-editor -p semio-s-artifact-procedural-2d-retained-source-laws -p semio-s-artifact-procedural-2d-io-sqlite -p semio-s-artifact-procedural-generation2d-pdf-export -p semio-s-artifact-procedural-2d-editor-dispatch --tests
```

**14** check `✏️s/🔌️plugins/🎞️animate/🗿️artifacts/🎬️presentation`, 1 crate(s)
```sh
python3 "$J" check "✏️s/🔌️plugins/🎞️animate/🗿️artifacts/🎬️presentation" -p semio-s-artifact-animate-presentation-mutations --tests
```

**15** check `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d`, 16 crate(s)
```sh
python3 "$J" check "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d" -p semio-s-artifact-procedural-3d-schema-descriptor -p semio-s-artifact-procedural-3d-editor-config -p semio-s-artifact-procedural-3d-model -p semio-s-artifact-procedural-3d-preview-eval -p semio-s-artifact-procedural-3d-io -p semio-s-artifact-procedural-3d-export-document -p semio-s-artifact-procedural-3d-viewer-commands -p semio-s-artifact-procedural-3d-viewer -p semio-s-artifact-procedural-3d-node-graph-edit -p semio-s-artifact-procedural-3d-editor-commands-2 -p semio-s-artifact-procedural-3d-editor-commands -p semio-s-artifact-procedural-3d-import-document -p semio-s-artifact-procedural-3d-editor-dispatch -p semio-s-artifact-procedural-3d-editor -p semio-s-artifact-procedural-generation3d -p semio-s-artifact-procedural-3d-editor-instance --tests
```

**16** check `✏️s/🧑‍💻dev/🧩️composition`, 1 crate(s)
```sh
python3 "$J" check "✏️s/🧑‍💻dev/🧩️composition" -p semio-s-composition-laws --tests
```

**17** check `✏️s`, 2 crate(s)
```sh
python3 "$J" check "✏️s" -p semio-s-spatial-kernel-semio-session -p semio-s-declared-inference --tests
```

**18** check `✏️s/🔌️plugins/📖️playbook/🗿️artifacts/📖️playbook`, 3 crate(s)
```sh
python3 "$J" check "✏️s/🔌️plugins/📖️playbook/🗿️artifacts/📖️playbook" -p semio-s-artifact-playbook-playbook-examples -p semio-s-artifact-playbook-playbook-inferences -p semio-s-artifact-playbook-playbook-v1 --tests
```

**19** check `✏️s/🔌️plugins/📖️playbook/🧩️extensions/🌀️procedural`, 1 crate(s)
```sh
python3 "$J" check "✏️s/🔌️plugins/📖️playbook/🧩️extensions/🌀️procedural" -p semio-s-plugin-playbook-procedural --tests
```

## Phase 2: brep extension (T26)

**20** about 285 tests
```sh
python3 "$J" test "✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep" -p semio-s-plugin-flow-brep-operators -p semio-s-plugin-flow-brep -p semio-s-plugin-flow-brep-tests --tests
```

If it fails inside the kernel, run the `semio-framework-3d-brep-*` steps next.

## Phase 3: all other tests, smallest first

Each package appears once. Counts are those of TESTS-B, else of the 2D or A list, else a static count of the post-B tree: use them for order, not as pass targets. A workspace union above 250 tests or 16 packages is split.

**21** about 1: s-artifact-stdio-semio
```sh
python3 "$J" test "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio" -p semio-s-artifact-stdio-semio --test record_spec_law
```

**22** about 2: s-artifact-cad-cad-io
```sh
python3 "$J" test "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad" -p semio-s-artifact-cad-cad-io --tests
```

**23** about 2: s-dev-gis-services
```sh
python3 "$J" test "✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services" -p semio-s-dev-gis-services --tests
```

**24** about 3: s-artifact-stdio-dxf-snapshot
```sh
python3 "$J" test "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖋️dxf" -p semio-s-artifact-stdio-dxf-snapshot --tests
```

**25** about 4: s-artifact-shooting-shooting-inferences
```sh
python3 "$J" test "✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting" -p semio-s-artifact-shooting-shooting-inferences --tests
```

**26** about 5: s-artifact-procedural-retained-source
```sh
python3 "$J" test "✏️s/🔌️plugins/🌀️procedural/🫀️foundation" -p semio-s-artifact-procedural-retained-source --tests
```

**27** about 6: s-plugin-flow-logic
```sh
python3 "$J" test "✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧠️logic" -p semio-s-plugin-flow-logic --tests
```

**28** about 6: s-artifact-stdio-svg-handcrafted-diff-codec-tests
```sh
python3 "$J" test "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎨️svg" -p semio-s-artifact-stdio-svg-handcrafted-diff-codec-tests --tests
```

**29** about 7: s-plugin-flow-text
```sh
python3 "$J" test "✏️s/🔌️plugins/🌊️flow/🧩️extensions/📝️text" -p semio-s-plugin-flow-text --tests
```

**30** about 8: s-plugin-flow-bim
```sh
python3 "$J" test "✏️s/🔌️plugins/🌊️flow/🧩️extensions/🏗️bim" -p semio-s-plugin-flow-bim --tests
```

**31** about 9: s-plugin-flow-list
```sh
python3 "$J" test "✏️s/🔌️plugins/🌊️flow/🧩️extensions/📃️list" -p semio-s-plugin-flow-list --tests
```

**32** about 9: s-artifact-raster-raster-io-formats
```sh
python3 "$J" test "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster" -p semio-s-artifact-raster-raster-io-formats --tests
```

**33** about 10: s-plugin-flow-dictionary
```sh
python3 "$J" test "✏️s/🔌️plugins/🌊️flow/🧩️extensions/📖️dictionary" -p semio-s-plugin-flow-dictionary --tests
```

**34** about 10: s-plugin-flow-primitive
```sh
python3 "$J" test "✏️s/🔌️plugins/🌊️flow/🧩️extensions/🔤️primitive" -p semio-s-plugin-flow-primitive --tests
```

**35** about 13: s-artifact-flow-flow-editor, s-artifact-flow-flow-editor-retained
```sh
python3 "$J" test "✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow" -p semio-s-artifact-flow-flow-editor -p semio-s-artifact-flow-flow-editor-retained --tests
```

**36** about 14: hub-procedural
```sh
python3 "$J" test "🌎️hub" -p semio-hub-procedural --tests
```

**37** about 15: s-artifact-note-note-v1
```sh
python3 "$J" test "✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note" -p semio-s-artifact-note-note-v1 --tests
```

**38** about 16: s-plugin-flow-math
```sh
python3 "$J" test "✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧮️math" -p semio-s-plugin-flow-math --tests
```

**39** about 17: s-artifact-stdio-step-geometry, s-artifact-stdio-step
```sh
python3 "$J" test "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step" -p semio-s-artifact-stdio-step-geometry -p semio-s-artifact-stdio-step --tests
```

**40** about 27: s-plugin-flow-draw
```sh
python3 "$J" test "✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw" -p semio-s-plugin-flow-draw --tests
```

**41** about 33: s-declared-inference, s-spatial-kernel-semio-session
```sh
python3 "$J" test "✏️s" -p semio-s-declared-inference -p semio-s-spatial-kernel-semio-session --tests
```

**42** about 38: s-plugin-playbook-procedural
```sh
python3 "$J" test "✏️s/🔌️plugins/📖️playbook/🧩️extensions/🌀️procedural" -p semio-s-plugin-playbook-procedural --tests
```

**43** about 48: s-artifact-stdio-dwg-write
```sh
python3 "$J" test "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg" -p semio-s-artifact-stdio-dwg-write --tests
```

**44** about 64: s-artifact-draw-drawing-write, s-artifact-draw-drawing-mutations
```sh
python3 "$J" test "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing" -p semio-s-artifact-draw-drawing-write -p semio-s-artifact-draw-drawing-mutations --tests
```

**45** about 72: s-artifact-procedural-3d-editor-commands, s-artifact-procedural-3d-editor-dispatch, s-artifact-procedural-3d-import-document, s-artifact-procedural-3d-mesh-convert, s-artifact-procedural-3d-mesh-repair, s-artifact-procedural-3d-editor, s-artifact-procedural-3d-terminology, s-artifact-procedural-3d-inferences, s-artifact-procedural-3d-analysis-measure, s-artifact-procedural-3d-mode-edit, s-artifact-procedural-3d-brep-surface, s-artifact-procedural-3d-editor-commands-2, s-artifact-procedural-3d-brep-curve, s-artifact-procedural-3d-viewer, s-artifact-procedural-3d-brep-intersect, s-artifact-procedural-3d-editor-config
```sh
python3 "$J" test "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d" -p semio-s-artifact-procedural-3d-editor-commands -p semio-s-artifact-procedural-3d-editor-dispatch -p semio-s-artifact-procedural-3d-import-document -p semio-s-artifact-procedural-3d-mesh-convert -p semio-s-artifact-procedural-3d-mesh-repair -p semio-s-artifact-procedural-3d-editor -p semio-s-artifact-procedural-3d-terminology -p semio-s-artifact-procedural-3d-inferences -p semio-s-artifact-procedural-3d-analysis-measure -p semio-s-artifact-procedural-3d-mode-edit -p semio-s-artifact-procedural-3d-brep-surface -p semio-s-artifact-procedural-3d-editor-commands-2 -p semio-s-artifact-procedural-3d-brep-curve -p semio-s-artifact-procedural-3d-viewer -p semio-s-artifact-procedural-3d-brep-intersect -p semio-s-artifact-procedural-3d-editor-config --tests
```

**46** about 77: s-artifact-playbook-playbook-examples, s-artifact-playbook-playbook-inferences, s-artifact-playbook-playbook-v1
```sh
python3 "$J" test "✏️s/🔌️plugins/📖️playbook/🗿️artifacts/📖️playbook" -p semio-s-artifact-playbook-playbook-examples -p semio-s-artifact-playbook-playbook-inferences -p semio-s-artifact-playbook-playbook-v1 --tests
```

**47** about 79: os-flow-host-preview-status, renderer-wgpu-shell-pointer, renderer-wgpu-shell-surfaces, os-flow-extensions-evaluation, os-flow-host-node-facts, os-flow-host-session, plugin-instance-commands, renderer-wgpu-app-runtime, os-flow-vcs, renderer-wgpu-shell-window-actions, os-flow-host-core, plugin-abi, os-flow, os-flow-extensions, os-flow-preview, framework-content
```sh
python3 "$J" test . -p semio-os-flow-host-preview-status -p semio-renderer-wgpu-shell-pointer -p semio-renderer-wgpu-shell-surfaces -p semio-os-flow-extensions-evaluation -p semio-os-flow-host-node-facts -p semio-os-flow-host-session -p semio-plugin-instance-commands -p semio-renderer-wgpu-app-runtime -p semio-os-flow-vcs -p semio-renderer-wgpu-shell-window-actions -p semio-os-flow-host-core -p semio-plugin-abi -p semio-os-flow -p semio-os-flow-extensions -p semio-os-flow-preview --tests
```

**48** about 81: framework-3d-brep-intersect, framework-3d-brep-kernel-contract, framework-3d-brep-shape-value, framework-3d-brep-boolean-stitch, framework-3d-brep-contract, framework-3d-brep-spline-construction, framework-kernel-media-jobs, framework-3d-brep-solid-topology, framework-3d-brep-engine-session, framework-value-native-schema-engine, framework-3d-brep-construction, framework-3d-brep-construction-editors, framework-2d-regions, framework-3d-mesh-journal, framework-replication-history-index, framework-3d-brep-arena
```sh
python3 "$J" test "🧰️framework" -p semio-framework-3d-brep-intersect -p semio-framework-3d-brep-kernel-contract -p semio-framework-3d-brep-shape-value -p semio-framework-3d-brep-boolean-stitch -p semio-framework-3d-brep-contract -p semio-framework-3d-brep-spline-construction -p semio-framework-kernel-media-jobs -p semio-framework-3d-brep-solid-topology -p semio-framework-3d-brep-engine-session -p semio-framework-value-native-schema-engine -p semio-framework-3d-brep-construction -p semio-framework-3d-brep-construction-editors -p semio-framework-2d-regions -p semio-framework-3d-mesh-journal -p semio-framework-replication-history-index -p semio-framework-3d-brep-arena --tests
```

**49** about 105: s-artifact-animate-presentation-mutations
```sh
python3 "$J" test "✏️s/🔌️plugins/🎞️animate/🗿️artifacts/🎬️presentation" -p semio-s-artifact-animate-presentation-mutations --tests
```

**50** about 119: s-artifact-gis-gismap-snapshot, s-artifact-gis-gismap-gismap, s-artifact-gis-gismap-mutations, s-artifact-gis-gismap-tests
```sh
python3 "$J" test "✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap" -p semio-s-artifact-gis-gismap-snapshot -p semio-s-artifact-gis-gismap-gismap -p semio-s-artifact-gis-gismap-mutations -p semio-s-artifact-gis-gismap-tests --tests
```

**51** about 121: s-artifact-stdio-semio-drawing-binary
```sh
python3 "$J" test "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio" -p semio-s-artifact-stdio-semio-drawing-binary --tests
```

**52** about 137: framework-value-native-decoding-tests
```sh
python3 "$J" test "🧰️framework" -p semio-framework-value-native-decoding-tests --tests
```

**53** about 141: s-artifact-layout-layout-diff, s-artifact-layout-layout-io, s-artifact-layout-layout-mutations
```sh
python3 "$J" test "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout" -p semio-s-artifact-layout-layout-diff -p semio-s-artifact-layout-layout-io -p semio-s-artifact-layout-layout-mutations --tests
```

**54** about 157: os-flow-host
```sh
python3 "$J" test . -p semio-os-flow-host --tests
```

**55** about 160: os-infinite-board-dag-host, os-flow-drawing
```sh
python3 "$J" test . -p semio-os-infinite-board-dag-host -p semio-os-flow-drawing --tests --features semio-os-infinite-board-dag-host/testkit
```

**56** about 174: s-artifact-procedural-generation3d
```sh
python3 "$J" test "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d" -p semio-s-artifact-procedural-generation3d --tests
```

**57** about 193: framework-expression, framework-3d-mesh-tests
```sh
python3 "$J" test "🧰️framework" -p semio-framework-expression -p semio-framework-3d-mesh-tests --tests
```

**58** about 194: s-artifact-procedural-3d-geometry-compute, s-artifact-procedural-3d-mesh-support, s-artifact-procedural-3d-phased-job, s-artifact-procedural-3d-brep-feature, s-artifact-procedural-3d-model, s-artifact-procedural-3d-geometry-service, s-artifact-procedural-3d-io-geometry, s-artifact-procedural-3d-preview-eval, s-artifact-procedural-3d-schema-descriptor, s-artifact-procedural-3d-editor-panels, s-artifact-procedural-3d-geometry
```sh
python3 "$J" test "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d" -p semio-s-artifact-procedural-3d-geometry-compute -p semio-s-artifact-procedural-3d-mesh-support -p semio-s-artifact-procedural-3d-phased-job -p semio-s-artifact-procedural-3d-brep-feature -p semio-s-artifact-procedural-3d-model -p semio-s-artifact-procedural-3d-geometry-service -p semio-s-artifact-procedural-3d-io-geometry -p semio-s-artifact-procedural-3d-preview-eval -p semio-s-artifact-procedural-3d-schema-descriptor -p semio-s-artifact-procedural-3d-editor-panels -p semio-s-artifact-procedural-3d-geometry --tests
```

**59** about 212: s-artifact-procedural-2d-editor-commands, s-artifact-procedural-generation2d-pdf-export, s-artifact-procedural-2d-examples, s-artifact-procedural-2d-mode-edit, s-artifact-procedural-2d-mode-generate, s-artifact-procedural-2d-host, s-artifact-procedural-2d-svg-publication, s-artifact-procedural-2d-io-binary, s-artifact-procedural-2d-retained-source-laws, s-artifact-procedural-2d-model, s-artifact-procedural-2d-viewer, s-artifact-procedural-2d-io, s-artifact-procedural-2d-io-sqlite, s-artifact-procedural-2d-io-text, s-artifact-procedural-2d-preview-eval, s-artifact-procedural-2d-editor
```sh
python3 "$J" test "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d" -p semio-s-artifact-procedural-2d-editor-commands -p semio-s-artifact-procedural-generation2d-pdf-export -p semio-s-artifact-procedural-2d-examples -p semio-s-artifact-procedural-2d-mode-edit -p semio-s-artifact-procedural-2d-mode-generate -p semio-s-artifact-procedural-2d-host -p semio-s-artifact-procedural-2d-svg-publication -p semio-s-artifact-procedural-2d-io-binary -p semio-s-artifact-procedural-2d-retained-source-laws -p semio-s-artifact-procedural-2d-model -p semio-s-artifact-procedural-2d-viewer -p semio-s-artifact-procedural-2d-io -p semio-s-artifact-procedural-2d-io-sqlite -p semio-s-artifact-procedural-2d-io-text -p semio-s-artifact-procedural-2d-preview-eval -p semio-s-artifact-procedural-2d-editor --tests
```

**60** about 215: framework-3d-brep-engine-tests, framework-3d-brep-curve, framework-3d-brep-curve-tests
```sh
python3 "$J" test "🧰️framework" -p semio-framework-3d-brep-engine-tests -p semio-framework-3d-brep-curve -p semio-framework-3d-brep-curve-tests --tests
```

**61** about 221: s-artifact-procedural-2d-mutations
```sh
python3 "$J" test "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d" -p semio-s-artifact-procedural-2d-mutations --tests
```

**62** about 223: framework-artifact-playbook-playbook, os-flow-operators, os-mcp-plugin-runtime, plugin-extension, os-kernel-neural-engine-model, os-kernel-neural-engine-registry, renderer-wgpu-program-bridge, os-kernel-dsl-derive-expand, plugin-tests-06-2, plugin
```sh
python3 "$J" test . -p semio-framework-artifact-playbook-playbook -p semio-os-flow-operators -p semio-os-mcp-plugin-runtime -p semio-plugin-extension -p semio-os-kernel-neural-engine-model -p semio-os-kernel-neural-engine-registry -p semio-renderer-wgpu-program-bridge -p semio-os-kernel-dsl-derive-expand -p semio-plugin-tests-06-2 -p semio-plugin --tests --features semio-plugin/artifact-app-testing,semio-plugin/original-actor-context-testing,semio-plugin/reserved-producer-testing
```

**63** about 234: os-infinite-board-dag-model, os-node-graph, renderer-wgpu-shell-tests-docs-3, os-kernel-neural-engine
```sh
python3 "$J" test . -p semio-os-infinite-board-dag-model -p semio-os-node-graph -p semio-renderer-wgpu-shell-tests-docs-3 -p semio-os-kernel-neural-engine --tests --features semio-os-infinite-board-dag-model/testkit
```

**64** about 234: framework-3d-brep-queries, framework-kernel-history, framework-job-receiving, framework-value-control-physical, framework-3d-brep-mesh-io, framework-3d-brep-representation, framework-3d-brep-validation, framework-3d-mesh-document, framework-3d-brep-queries-tests, framework-3d-brep-boolean, framework-value-snapshot-projection, framework-3d-brep-boolean-unit-tests
```sh
python3 "$J" test "🧰️framework" -p semio-framework-3d-brep-queries -p semio-framework-kernel-history -p semio-framework-job-receiving -p semio-framework-value-control-physical -p semio-framework-3d-brep-mesh-io -p semio-framework-3d-brep-representation -p semio-framework-3d-brep-validation -p semio-framework-3d-mesh-document -p semio-framework-3d-brep-queries-tests -p semio-framework-3d-brep-boolean -p semio-framework-value-snapshot-projection -p semio-framework-3d-brep-boolean-unit-tests --tests
```

**65** about 238: s-artifact-stdio-semio-cad-export, s-artifact-stdio-semio-drawing-inferences, s-artifact-stdio-semio-drawing-pdf-export, s-artifact-stdio-semio-drawing-schema, s-artifact-stdio-semio-drawing-svg-export, s-artifact-stdio-semio-drawing, s-artifact-stdio-semio-drawing-mut-family-2, s-artifact-stdio-semio-drawing-io, s-artifact-stdio-semio-base-examples, s-artifact-stdio-semio-drawing-import, s-artifact-stdio-semio-mesh-export, s-artifact-stdio-semio-drawing-editor, s-artifact-stdio-semio-drawing-export, s-artifact-stdio-semio-sqlite-laws-1
```sh
python3 "$J" test "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio" -p semio-s-artifact-stdio-semio-cad-export -p semio-s-artifact-stdio-semio-drawing-inferences -p semio-s-artifact-stdio-semio-drawing-pdf-export -p semio-s-artifact-stdio-semio-drawing-schema -p semio-s-artifact-stdio-semio-drawing-svg-export -p semio-s-artifact-stdio-semio-drawing -p semio-s-artifact-stdio-semio-drawing-mut-family-2 -p semio-s-artifact-stdio-semio-drawing-io -p semio-s-artifact-stdio-semio-base-examples -p semio-s-artifact-stdio-semio-drawing-import -p semio-s-artifact-stdio-semio-mesh-export -p semio-s-artifact-stdio-semio-drawing-editor -p semio-s-artifact-stdio-semio-drawing-export -p semio-s-artifact-stdio-semio-sqlite-laws-1 --tests
```

**66** about 247: framework-3d-brep-engine, framework-value-paged-list, framework-kernel, framework-mesh-engine, framework-value-retained-clone
```sh
python3 "$J" test "🧰️framework" -p semio-framework-3d-brep-engine -p semio-framework-value-paged-list -p semio-framework-kernel -p semio-framework-mesh-engine -p semio-framework-value-retained-clone --tests
```

**67** about 248: framework-diagnostic, framework-3d-brep-analysis, framework-3d-brep-tessellation, framework-3d-brep-queries-location, framework-3d-brep-intersect-tests, framework-3d-brep-construction-unit-tests, framework-3d-brep-surface
```sh
python3 "$J" test "🧰️framework" -p semio-framework-diagnostic -p semio-framework-3d-brep-analysis -p semio-framework-3d-brep-tessellation -p semio-framework-3d-brep-queries-location -p semio-framework-3d-brep-intersect-tests -p semio-framework-3d-brep-construction-unit-tests -p semio-framework-3d-brep-surface --tests
```

**68** about 365: s-composition-laws
```sh
python3 "$J" test "✏️s/🧑‍💻dev/🧩️composition" -p semio-s-composition-laws --tests
```

## Notes

- `record_spec_law` fails until the drawing record spec is regenerated with `SEMIO_RECORD_SPEC_WRITE=1` (step 3 of `native-tests-2d.md`); the runner does not forward the variable. The drawing pack laws may need the two `.pack.semio` fixtures regenerated.
- Read a grant failure in retained brep tests as a quote problem first (`generation3d-next/GRANTS.md`). Do not force ignored tests.
- Expected failures are listed in `TESTS-A.md`, `TESTS-B.md` and `native-tests-2d.md`; the TypeScript, Python, wasm and browser checks there are not part of this order.
