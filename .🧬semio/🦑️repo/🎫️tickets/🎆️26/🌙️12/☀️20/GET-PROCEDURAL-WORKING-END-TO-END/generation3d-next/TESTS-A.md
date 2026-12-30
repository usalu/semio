# 🧪️ Stack A: native verification commands, in run order

Basis: `apply-all.sh --check` passed (115 patches) on 2026-12-23 05:02 against the live tree. Counts come from a scratch post-apply overlay; live was not touched. Nothing was compiled or run.

## Before C1
1. `sh "$T/generation3d-next/apply-all.sh"` from the repo root (`T` = the ticket folder).
2. If another machine's crate is missing: `python3 "$T/bridge-crates.py" /Users/ueli/Documents/semio` (`remove` before publication).
3. `"$T/refresh-locks.sh" <minutes since apply, with margin, e.g. 30>`, then `cargo metadata --locked` confirmation for hub, root, `✏️s`, framework (per apply-all follow-up 1). The script only refreshes locks of manifests changed within that window. Drawing import adds external `resvg` (dev), so resolution may need network.
4. The job runner must be running in the coordinating session: `python3 "$T/one-local-cargo.py" run`.

```sh
J="$T/one-local-cargo.py"   # each call prints a job number; python3 "$J" wait <number>
```
Jobs run one at a time in hand-in order. `check` adds `--keep-going`, `test` adds `--no-fail-fast`.

## How to read the counts
`#[test]`/`#[…::test]` attributes in files reachable by `mod`/`#[path]`/`include!` from each package's `[lib]`, `[[test]]` and `tests/*.rs` roots, post-apply. Static count: `cfg`-gated tests (e.g. wasm-only) or macro-generated ones can make cargo's total differ. "run" excludes `#[ignore]`. Totals: **2159 run, 4 ignored**, 140 crates checked.
A crate is listed when stack A touches its manifest or a file its module tree includes (also fixtures via `include_str!`). Unchanged downstream consumers are not listed.

## Special setup and likely failures
- `semio-os-infinite-board-dag-host` / `-dag-model`: all test targets have `required-features = ["testkit"]`; without `--features` (included below) they are skipped silently.
- Drawing fixtures (apply-all follow-ups 2–3): the record-spec law in `semio-s-artifact-stdio-semio` needs `SEMIO_RECORD_SPEC_WRITE=1` once, then restore its annotations (the runner passes its own environment to cargo, so set it on the `run` process or run that job by hand). The two `🎒️.pack.semio` fixtures may need regeneration; drawing crates and `…semio-sqlite-laws-1` may fail until then.
- `semio-s-artifact-procedural-2d-editor`: `📤️svg-file/🧪️tests` (2 tests) is not adapted by any stack A patch and `14-notes.md` expects it to fail.
- `14-notes.md` also expected failures in mounted generation2d composition laws and settled-hop preview-eval laws; 14e adapts some, unverified.
- `semio-s-composition-laws` and `semio-os-mcp-plugin-runtime` are heavy; follow-up 4 (repackaged brep/list/bim components, generation2d descriptors, canvas wasm) is not a Cargo step and tests that load packaged artifacts may need it.
- `semio-framework-3d-brep-engine-tests`: 2 ignored (slow curved integration; import close not converging). Do not force with `--ignored`.
- Optional env only (no setup needed): `SEMIO_CANVAS_PICTURES`, `SEMIO_ISO_*_OUTPUT`, `SEMIO_G2D_TEXT_ARCHIVE_OUT`, `SEMIO_TEST_ARTIFACT_DIR`.
- Kernel memory grant quotes are unmeasured (`GRANTS.md`; `190` is not in stack A): a grant failure in retained brep tests is a quote problem first.
- Orphan test file: `🌊️flow/🖍️drawing/🔐️scene-read/🧪️tests/🦀️rectangle.rs` (patch 03, 2 tests) is referenced by no module or manifest found, so it never runs. Wire it or delete it.
- TypeScript oracle tests named in the notes are outside this list.

## Phase 1: compile (crates and test targets), leaf first
**C1** — after: none; 36 crate(s), no tests run
```sh
python3 "$J" check "🧰️framework" -p semio-framework-3d-brep-construction-unit-tests -p semio-framework-3d-brep-engine-tests -p semio-framework-3d-brep-intersect-tests -p semio-framework-3d-mesh-tests -p semio-framework-3d-brep-arena -p semio-framework-3d-brep-curve -p semio-framework-2d-regions -p semio-framework-3d-brep-surface -p semio-framework-diagnostic -p semio-framework-3d-mesh-contract -p semio-framework-kernel-history -p semio-framework-3d-brep-contract -p semio-framework-kernel-media-jobs -p semio-framework-mesh-engine -p semio-framework-3d-mesh-document -p semio-framework-3d-mesh-journal -p semio-framework-3d-brep-representation -p semio-framework-3d-brep-intersect -p semio-framework-3d-brep-kernel-contract -p semio-framework-3d -p semio-framework-3d-brep-queries -p semio-framework-3d-brep-tessellation -p semio-framework-3d-brep-validation -p semio-framework-3d-brep-construction -p semio-framework-3d-brep-offset -p semio-framework-3d-brep-spline-construction -p semio-framework-3d-brep-sweep -p semio-framework-3d-brep-boolean -p semio-framework-3d-brep-mesh-io -p semio-framework-3d-brep-solid-topology -p semio-framework-3d-brep-solid-transaction -p semio-framework-3d-brep-analysis -p semio-framework-3d-brep-native-registry -p semio-framework-3d-brep-shape-value -p semio-framework-3d-brep-engine -p semio-framework-kernel --tests
```

**C2** — after: C1; 1 crate(s), no tests run
```sh
python3 "$J" check "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg" -p semio-s-artifact-stdio-dwg-geometry --tests
```

**C3** — after: C1; 1 crate(s), no tests run
```sh
python3 "$J" check "✏️s/🧑‍💻dev/🧩️composition" -p semio-s-composition-laws --tests
```

**C4** — after: C1; 24 crate(s), no tests run
```sh
python3 "$J" check "." -p semio-os-kernel-neural-engine-model -p semio-os-kernel-neural-engine-registry -p semio-os-kernel-neural-engine -p semio-os-flow-host-preview-status -p semio-os-flow-drawing -p semio-plugin-abi -p semio-os-flow-vcs -p semio-os-flow-operators -p semio-os-infinite-board-dag-model -p semio-os-infinite-board-dag-host -p semio-os-flow-extensions-evaluation -p semio-os-flow-extensions -p semio-os-flow-host-node-facts -p semio-plugin-instance-commands -p semio-os-flow-host-core -p semio-os-flow-host-session -p semio-os-mcp-plugin-runtime -p semio-os-flow -p semio-os-flow-preview -p semio-renderer-wgpu-shell-surfaces -p semio-renderer-wgpu-shell-window-actions -p semio-renderer-wgpu-shell-pointer -p semio-renderer-wgpu-app-runtime -p semio-renderer-wgpu-shell-tests-docs-3 --tests --features semio-os-infinite-board-dag-model/testkit,semio-os-infinite-board-dag-host/testkit
```

**C5** — after: C4; 2 crate(s), no tests run
```sh
python3 "$J" check "✏️s" -p semio-s-spatial-kernel-semio-operator-registration -p semio-s-spatial-kernel-semio-session --tests
```

**C6** — after: C4; 1 crate(s), no tests run
```sh
python3 "$J" check "✏️s/🔌️plugins/🌊️flow/🧩️extensions/🏗️bim" -p semio-s-plugin-flow-bim --tests
```

**C7** — after: C4; 1 crate(s), no tests run
```sh
python3 "$J" check "✏️s/🔌️plugins/🌊️flow/🧩️extensions/📃️list" -p semio-s-plugin-flow-list --tests
```

**C8** — after: C4; 1 crate(s), no tests run
```sh
python3 "$J" check "✏️s/🔌️plugins/🌊️flow/🧩️extensions/📖️dictionary" -p semio-s-plugin-flow-dictionary --tests
```

**C9** — after: C4; 1 crate(s), no tests run
```sh
python3 "$J" check "✏️s/🔌️plugins/🌊️flow/🧩️extensions/🔤️primitive" -p semio-s-plugin-flow-primitive --tests
```

**C10** — after: C4; 1 crate(s), no tests run
```sh
python3 "$J" check "✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧠️logic" -p semio-s-plugin-flow-logic --tests
```

**C11** — after: C4; 1 crate(s), no tests run
```sh
python3 "$J" check "✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧮️math" -p semio-s-plugin-flow-math --tests
```

**C12** — after: C4; 1 crate(s), no tests run
```sh
python3 "$J" check "✏️s/🔌️plugins/🌊️flow/🧩️extensions/📝️text" -p semio-s-plugin-flow-text --tests
```

**C13** — after: C4; 1 crate(s), no tests run
```sh
python3 "$J" check "✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw" -p semio-s-plugin-flow-draw --tests
```

**C14** — after: C4; 8 crate(s), no tests run
```sh
python3 "$J" check "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d" -p semio-s-artifact-procedural-2d-model -p semio-s-artifact-procedural-2d-preview-eval -p semio-s-artifact-procedural-2d-editor-panels -p semio-s-artifact-procedural-2d-io-text -p semio-s-artifact-procedural-2d-viewer -p semio-s-artifact-procedural-2d-mode-edit -p semio-s-artifact-procedural-2d-node-graph-edit -p semio-s-artifact-procedural-2d-editor-commands --tests
```

**C15** — after: C2, C4; 17 crate(s), no tests run
```sh
python3 "$J" check "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio" -p semio-s-artifact-stdio-semio-base-examples -p semio-s-artifact-stdio-semio-drawing-snapshot -p semio-s-artifact-stdio-semio-drawing-inferences -p semio-s-artifact-stdio-semio-drawing-schema -p semio-s-artifact-stdio-semio-drawing-mut-family-2 -p semio-s-artifact-stdio-semio-drawing-editor -p semio-s-artifact-stdio-semio-drawing-binary -p semio-s-artifact-stdio-semio-drawing-io -p semio-s-artifact-stdio-semio-drawing -p semio-s-artifact-stdio-semio-drawing-svg-export -p semio-s-artifact-stdio-semio-drawing-png-export -p semio-s-artifact-stdio-semio-drawing-import -p semio-s-artifact-stdio-semio-drawing-pdf-export -p semio-s-artifact-stdio-semio-drawing-export -p semio-s-artifact-stdio-semio-snapshot -p semio-s-artifact-stdio-semio-mesh-export -p semio-s-artifact-stdio-semio-sqlite-laws-1 --tests
```

**C16** — after: C4; 14 crate(s), no tests run
```sh
python3 "$J" check "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d" -p semio-s-artifact-procedural-3d-terminology -p semio-s-artifact-procedural-3d-geometry-value -p semio-s-artifact-procedural-3d-geometry-compute -p semio-s-artifact-procedural-3d-brep-curve -p semio-s-artifact-procedural-3d-mesh-support -p semio-s-artifact-procedural-3d-phased-job -p semio-s-artifact-procedural-3d-mesh-convert -p semio-s-artifact-procedural-3d-mesh-repair -p semio-s-artifact-procedural-3d-analysis-measure -p semio-s-artifact-procedural-3d-brep-feature -p semio-s-artifact-procedural-3d-brep-surface -p semio-s-artifact-procedural-3d-brep-intersect -p semio-s-artifact-procedural-3d-geometry -p semio-s-artifact-procedural-3d-inferences --tests
```

**C17** — after: C5; 1 crate(s), no tests run
```sh
python3 "$J" check "✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep" -p semio-s-plugin-flow-brep-mesh --tests
```

**C18** — after: C5; 2 crate(s), no tests run
```sh
python3 "$J" check "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step" -p semio-s-artifact-stdio-step-geometry -p semio-s-artifact-stdio-step --tests
```

**C19** — after: C15; 1 crate(s), no tests run
```sh
python3 "$J" check "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing" -p semio-s-artifact-draw-drawing-write --tests
```

**C20** — after: C15; 1 crate(s), no tests run
```sh
python3 "$J" check "✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap" -p semio-s-artifact-gis-gismap-snapshot --tests
```

**C21** — after: C15; 1 crate(s), no tests run
```sh
python3 "$J" check "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly" -p semio-s-artifact-lowpoly-lowpoly-commands --tests
```

**C22** — after: C15; 1 crate(s), no tests run
```sh
python3 "$J" check "✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note" -p semio-s-artifact-note-note-v1 --tests
```

**C23** — after: C15; 1 crate(s), no tests run
```sh
python3 "$J" check "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout" -p semio-s-artifact-layout-layout-io --tests
```

**C24** — after: C15; 1 crate(s), no tests run
```sh
python3 "$J" check "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d" -p semio-s-artifact-procedural-3d-preview-eval --tests
```

**C25** — after: C15; 1 crate(s), no tests run
```sh
python3 "$J" check "✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting" -p semio-s-artifact-shooting-shooting-inferences --tests
```

**C26** — after: C15; 2 crate(s), no tests run
```sh
python3 "$J" check "✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow" -p semio-s-artifact-flow-flow-editor-retained -p semio-s-artifact-flow-flow-editor --tests
```

**C27** — after: C15; 1 crate(s), no tests run
```sh
python3 "$J" check "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster" -p semio-s-artifact-raster-raster-io-formats --tests
```

**C28** — after: C14, C15; 4 crate(s), no tests run
```sh
python3 "$J" check "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d" -p semio-s-artifact-procedural-2d-io -p semio-s-artifact-procedural-2d-svg-publication -p semio-s-artifact-procedural-2d-editor -p semio-s-artifact-procedural-generation2d --tests
```

**C29** — after: C18; 1 crate(s), no tests run
```sh
python3 "$J" check "✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep" -p semio-s-plugin-flow-brep-original-jobs --tests
```

**C30** — after: C2, C18; 2 crate(s), no tests run
```sh
python3 "$J" check "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio" -p semio-s-artifact-stdio-semio-brep-import -p semio-s-artifact-stdio-semio-brep-export --tests
```

**C31** — after: C16, C18, C24; 6 crate(s), no tests run
```sh
python3 "$J" check "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d" -p semio-s-artifact-procedural-3d-io-geometry -p semio-s-artifact-procedural-3d-geometry-service -p semio-s-artifact-procedural-3d-mode-edit -p semio-s-artifact-procedural-3d-editor-panels -p semio-s-artifact-procedural-3d-node-graph-edit -p semio-s-artifact-procedural-generation3d --tests
```

**C32** — after: C15, C30; 1 crate(s), no tests run
```sh
python3 "$J" check "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad" -p semio-s-artifact-cad-cad-io --tests
```

**C33** — after: C6, C7, C8, C9, C10, C11, C12, C13, C15, C17, C29, C30; 2 crate(s), no tests run
```sh
python3 "$J" check "✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep" -p semio-s-plugin-flow-brep -p semio-s-plugin-flow-brep-tests --tests
```

## Phase 2: tests

**T1** — after: C1; expect **525 run, 2 ignored**: framework-3d-brep-construction-unit-tests 4, framework-3d-brep-engine-tests 49 (+2 ignored), framework-3d-mesh-tests 97, framework-3d-brep-arena 4, framework-3d-brep-curve 1, framework-2d-regions 10, framework-3d-brep-surface 1, framework-diagnostic 27, framework-kernel-history 15, framework-3d-brep-contract 2, framework-kernel-media-jobs 2, framework-mesh-engine 54, framework-3d-mesh-document 20, framework-3d-mesh-journal 10, framework-3d-brep-intersect 1, framework-3d-brep-kernel-contract 1, framework-3d-brep-queries 3, framework-3d-brep-tessellation 32, framework-3d-brep-validation 20, framework-3d-brep-construction 6, framework-3d-brep-spline-construction 2, framework-3d-brep-boolean 21, framework-3d-brep-mesh-io 18, framework-3d-brep-solid-topology 3, framework-3d-brep-analysis 29, framework-3d-brep-shape-value 1, framework-3d-brep-engine 45, framework-kernel 47
```sh
python3 "$J" test "🧰️framework" -p semio-framework-3d-brep-construction-unit-tests -p semio-framework-3d-brep-engine-tests -p semio-framework-3d-mesh-tests -p semio-framework-3d-brep-arena -p semio-framework-3d-brep-curve -p semio-framework-2d-regions -p semio-framework-3d-brep-surface -p semio-framework-diagnostic -p semio-framework-kernel-history -p semio-framework-3d-brep-contract -p semio-framework-kernel-media-jobs -p semio-framework-mesh-engine -p semio-framework-3d-mesh-document -p semio-framework-3d-mesh-journal -p semio-framework-3d-brep-intersect -p semio-framework-3d-brep-kernel-contract -p semio-framework-3d-brep-queries -p semio-framework-3d-brep-tessellation -p semio-framework-3d-brep-validation -p semio-framework-3d-brep-construction -p semio-framework-3d-brep-spline-construction -p semio-framework-3d-brep-boolean -p semio-framework-3d-brep-mesh-io -p semio-framework-3d-brep-solid-topology -p semio-framework-3d-brep-analysis -p semio-framework-3d-brep-shape-value -p semio-framework-3d-brep-engine -p semio-framework-kernel --tests
```

**T2** — after: C3, T1; expect **192 run, 0 ignored**: s-composition-laws 192
```sh
python3 "$J" test "✏️s/🧑‍💻dev/🧩️composition" -p semio-s-composition-laws --tests
```

**T3** — after: C4, T1; expect **480 run, 2 ignored**: os-kernel-neural-engine-model 20, os-kernel-neural-engine-registry 20, os-kernel-neural-engine 70 (+1 ignored), os-flow-host-preview-status 1, os-flow-drawing 84, plugin-abi 10, os-flow-vcs 5, os-flow-operators 17, os-infinite-board-dag-model 43, os-infinite-board-dag-host 77, os-flow-extensions-evaluation 2, os-flow-extensions 9, os-flow-host-node-facts 2, plugin-instance-commands 2, os-flow-host-core 8, os-flow-host-session 2, os-mcp-plugin-runtime 17 (+1 ignored), os-flow 9, os-flow-preview 10, renderer-wgpu-shell-surfaces 1, renderer-wgpu-shell-window-actions 5, renderer-wgpu-shell-pointer 1, renderer-wgpu-app-runtime 2, renderer-wgpu-shell-tests-docs-3 63
```sh
python3 "$J" test "." -p semio-os-kernel-neural-engine-model -p semio-os-kernel-neural-engine-registry -p semio-os-kernel-neural-engine -p semio-os-flow-host-preview-status -p semio-os-flow-drawing -p semio-plugin-abi -p semio-os-flow-vcs -p semio-os-flow-operators -p semio-os-infinite-board-dag-model -p semio-os-infinite-board-dag-host -p semio-os-flow-extensions-evaluation -p semio-os-flow-extensions -p semio-os-flow-host-node-facts -p semio-plugin-instance-commands -p semio-os-flow-host-core -p semio-os-flow-host-session -p semio-os-mcp-plugin-runtime -p semio-os-flow -p semio-os-flow-preview -p semio-renderer-wgpu-shell-surfaces -p semio-renderer-wgpu-shell-window-actions -p semio-renderer-wgpu-shell-pointer -p semio-renderer-wgpu-app-runtime -p semio-renderer-wgpu-shell-tests-docs-3 --tests --features semio-os-infinite-board-dag-model/testkit,semio-os-infinite-board-dag-host/testkit
```

**T4** — after: C5, T3; expect **27 run, 0 ignored**: s-spatial-kernel-session 27
```sh
python3 "$J" test "✏️s" -p semio-s-spatial-kernel-semio-session --tests
```

**T5** — after: C6, T3; expect **3 run, 0 ignored**: s-plugin-flow-bim 3
```sh
python3 "$J" test "✏️s/🔌️plugins/🌊️flow/🧩️extensions/🏗️bim" -p semio-s-plugin-flow-bim --tests
```

**T6** — after: C7, T3; expect **9 run, 0 ignored**: s-plugin-flow-list 9
```sh
python3 "$J" test "✏️s/🔌️plugins/🌊️flow/🧩️extensions/📃️list" -p semio-s-plugin-flow-list --tests
```

**T7** — after: C8, T3; expect **10 run, 0 ignored**: s-plugin-flow-dictionary 10
```sh
python3 "$J" test "✏️s/🔌️plugins/🌊️flow/🧩️extensions/📖️dictionary" -p semio-s-plugin-flow-dictionary --tests
```

**T8** — after: C9, T3; expect **10 run, 0 ignored**: s-plugin-flow-primitive 10
```sh
python3 "$J" test "✏️s/🔌️plugins/🌊️flow/🧩️extensions/🔤️primitive" -p semio-s-plugin-flow-primitive --tests
```

**T9** — after: C10, T3; expect **6 run, 0 ignored**: s-plugin-flow-logic 6
```sh
python3 "$J" test "✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧠️logic" -p semio-s-plugin-flow-logic --tests
```

**T10** — after: C11, T3; expect **16 run, 0 ignored**: s-plugin-flow-math 16
```sh
python3 "$J" test "✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧮️math" -p semio-s-plugin-flow-math --tests
```

**T11** — after: C12, T3; expect **7 run, 0 ignored**: s-plugin-flow-text 7
```sh
python3 "$J" test "✏️s/🔌️plugins/🌊️flow/🧩️extensions/📝️text" -p semio-s-plugin-flow-text --tests
```

**T12** — after: C13, T3; expect **29 run, 0 ignored**: s-plugin-flow-draw 29
```sh
python3 "$J" test "✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw" -p semio-s-plugin-flow-draw --tests
```

**T13** — after: C14, T3; expect **61 run, 0 ignored**: s-artifact-procedural-2d-model 11, s-artifact-procedural-2d-preview-eval 23, s-artifact-procedural-2d-io-text 14, s-artifact-procedural-2d-viewer 9, s-artifact-procedural-2d-mode-edit 3, s-artifact-procedural-2d-editor-commands 1
```sh
python3 "$J" test "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d" -p semio-s-artifact-procedural-2d-model -p semio-s-artifact-procedural-2d-preview-eval -p semio-s-artifact-procedural-2d-io-text -p semio-s-artifact-procedural-2d-viewer -p semio-s-artifact-procedural-2d-mode-edit -p semio-s-artifact-procedural-2d-editor-commands --tests
```

**T14** — after: C15, T3; expect **113 run, 0 ignored**: s-artifact-stdio-drawing-mut-family-2 1, s-artifact-stdio-drawing-editor 5, s-artifact-stdio-drawing-io 3, s-artifact-stdio-drawing 8, s-artifact-stdio-drawing-svg-export 5, s-artifact-stdio-drawing-import 6, s-artifact-stdio-drawing-pdf-export 5, s-artifact-stdio-drawing-export 24, s-artifact-stdio-mesh-export 4, s-artifact-stdio-sqlite-laws-1 52
```sh
python3 "$J" test "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio" -p semio-s-artifact-stdio-semio-drawing-mut-family-2 -p semio-s-artifact-stdio-semio-drawing-editor -p semio-s-artifact-stdio-semio-drawing-io -p semio-s-artifact-stdio-semio-drawing -p semio-s-artifact-stdio-semio-drawing-svg-export -p semio-s-artifact-stdio-semio-drawing-import -p semio-s-artifact-stdio-semio-drawing-pdf-export -p semio-s-artifact-stdio-semio-drawing-export -p semio-s-artifact-stdio-semio-mesh-export -p semio-s-artifact-stdio-semio-sqlite-laws-1 --tests
```

**T15** — after: C16, T3; expect **115 run, 0 ignored**: s-artifact-procedural-3d-terminology 3, s-artifact-procedural-3d-geometry-compute 10, s-artifact-procedural-3d-brep-curve 7, s-artifact-procedural-3d-mesh-support 10, s-artifact-procedural-3d-phased-job 11, s-artifact-procedural-3d-mesh-convert 2, s-artifact-procedural-3d-mesh-repair 2, s-artifact-procedural-3d-analysis-measure 5, s-artifact-procedural-3d-brep-feature 12, s-artifact-procedural-3d-brep-surface 6, s-artifact-procedural-3d-brep-intersect 8, s-artifact-procedural-3d-geometry 35, s-artifact-procedural-3d-inferences 4
```sh
python3 "$J" test "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d" -p semio-s-artifact-procedural-3d-terminology -p semio-s-artifact-procedural-3d-geometry-compute -p semio-s-artifact-procedural-3d-brep-curve -p semio-s-artifact-procedural-3d-mesh-support -p semio-s-artifact-procedural-3d-phased-job -p semio-s-artifact-procedural-3d-mesh-convert -p semio-s-artifact-procedural-3d-mesh-repair -p semio-s-artifact-procedural-3d-analysis-measure -p semio-s-artifact-procedural-3d-brep-feature -p semio-s-artifact-procedural-3d-brep-surface -p semio-s-artifact-procedural-3d-brep-intersect -p semio-s-artifact-procedural-3d-geometry -p semio-s-artifact-procedural-3d-inferences --tests
```

**T16** — after: C18, T4; expect **17 run, 0 ignored**: s-artifact-stdio-step-geometry 2, s-artifact-stdio-step 15
```sh
python3 "$J" test "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step" -p semio-s-artifact-stdio-step-geometry -p semio-s-artifact-stdio-step --tests
```

**T17** — after: C19, T14; expect **18 run, 0 ignored**: s-artifact-draw-drawing-write 18
```sh
python3 "$J" test "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing" -p semio-s-artifact-draw-drawing-write --tests
```

**T18** — after: C20, T14; expect **1 run, 0 ignored**: s-artifact-gis-gismap-snapshot 1
```sh
python3 "$J" test "✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap" -p semio-s-artifact-gis-gismap-snapshot --tests
```

**T19** — after: C22, T14; expect **2 run, 0 ignored**: s-artifact-note-note-v1 2
```sh
python3 "$J" test "✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note" -p semio-s-artifact-note-note-v1 --tests
```

**T20** — after: C23, T14; expect **44 run, 0 ignored**: s-artifact-layout-layout-io 44
```sh
python3 "$J" test "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout" -p semio-s-artifact-layout-layout-io --tests
```

**T21** — after: C24, T14; expect **21 run, 0 ignored**: s-artifact-procedural-3d-preview-eval 21
```sh
python3 "$J" test "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d" -p semio-s-artifact-procedural-3d-preview-eval --tests
```

**T22** — after: C26, T14; expect **11 run, 0 ignored**: s-artifact-flow-flow-editor-retained 10, s-artifact-flow-flow-editor 1
```sh
python3 "$J" test "✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow" -p semio-s-artifact-flow-flow-editor-retained -p semio-s-artifact-flow-flow-editor --tests
```

**T23** — after: C28, T13, T14; expect **48 run, 0 ignored**: s-artifact-procedural-2d-io 11, s-artifact-procedural-2d-svg-publication 4, s-artifact-procedural-2d-editor 33
```sh
python3 "$J" test "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d" -p semio-s-artifact-procedural-2d-io -p semio-s-artifact-procedural-2d-svg-publication -p semio-s-artifact-procedural-2d-editor --tests
```

**T24** — after: C31, T15, T16, T21; expect **195 run, 0 ignored**: s-artifact-procedural-3d-io-geometry 15, s-artifact-procedural-3d-geometry-service 13, s-artifact-procedural-3d-mode-edit 5, s-artifact-procedural-3d-editor-panels 30, s-artifact-procedural-generation3d 132
```sh
python3 "$J" test "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d" -p semio-s-artifact-procedural-3d-io-geometry -p semio-s-artifact-procedural-3d-geometry-service -p semio-s-artifact-procedural-3d-mode-edit -p semio-s-artifact-procedural-3d-editor-panels -p semio-s-artifact-procedural-generation3d --tests
```

**T25** — after: C32, T14; expect **2 run, 0 ignored**: s-artifact-cad-cad-io 2
```sh
python3 "$J" test "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad" -p semio-s-artifact-cad-cad-io --tests
```

**T26** — after: C33, T5, T6, T7, T8, T9, T10, T11, T12, T14; expect **197 run, 0 ignored**: s-plugin-flow-brep 3, s-plugin-flow-brep-tests 194
```sh
python3 "$J" test "✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep" -p semio-s-plugin-flow-brep -p semio-s-plugin-flow-brep-tests --tests
```

## 2D

The 2D session’s ordered list for stack A (30 check, 23 test commands, 1845 tests and 1 ignored expected, with prerequisites) is `../native-tests-2d.md`; its regeneration commands are in `../generation2d-next/tests-a-answers.md`.
