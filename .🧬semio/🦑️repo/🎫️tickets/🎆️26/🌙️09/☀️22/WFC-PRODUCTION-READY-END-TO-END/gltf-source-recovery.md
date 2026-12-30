# glTF Rust source recovery

The dual-target preflight identified missing editor, meshopt and scene-assembly owners. The g1-m10 caller hashes matched the live editor package (`f96c29a4…`), schema package (`1997b21a…`) and IO source (`6aa61256…`). The missing meshopt and scene-assembly owners were restored byte-for-byte, together with the absent example, editor and viewer owners referenced by the editor package. Further source evaluation identified seven scene-assembly submodules, five example GLB assets and command, inspection and viewer submodules. Their immediate caller hashes also matched the peer; all files were created exclusively and verified against peer SHA-256. The recovery scripts in this ticket preserve the exact requested paths and comparison procedure.

`gltf-source-check.ts` runs the actual Rust source closure evaluator with wasm32/WASI p2 configuration. It resolves the editor package (44 files), schema package (9) and model snapshot package (23). No Cargo compilation or behavior tests were run.

The WASI p2 test source evaluator now resolves editor 79 files, model 10, snapshot 25 and Draco 7. Missing test owners and seven test fixtures were restored exclusively from g1-m10 after their direct callers matched. Source closure is not compilation or test execution.

Read-only inspection of release cut `188644e2f386` found meshopt, scene assembly and its seven child modules, and five example GLBs byte-identical to the live worktree. The cut also has the five example owners and the three editor/viewer parent owners, but lacks all 15 later restored command, thumbnail and viewer child production sources. It predates the final editor recovery and cannot provide a complete glTF editor closure. The cut was not modified.
