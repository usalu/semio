# Native Descriptor Link Memory Options

The Process descriptor test was interrupted with a 3,072 MB grant after reaching the root component; the reported aggregate peak was 7,211 MB. The existing wrapper already selects pinned Rust Mach-O LLD and one thread. Linker help says `--read-workers=0` and `--icf=none` are already defaults, so adding them does not establish a lower-memory configuration.

The Process descriptor test currently does not use the `-C strip=symbols` override already used by the router and editor integration tests. A targeted test-only override may reduce output and symbol handling, but no peak-memory saving has been measured. LLD also supports `-C link-arg=-no-deduplicate-symbol-strings`, which can enlarge output and may affect link speed; its memory impact is unknown. A tiny compatible-SDK test should establish basic option support and runtime behavior before measuring the actual descriptor link. Preserve the existing compiler arguments, SDK discovery and test selection.

The pinned native toolchain includes a dynamic Rust standard library, and root-only `-C prefer-dynamic` is supported. It may reduce static inputs, but introduces runtime library resolution and possible dependency-format conflicts; verify with a small actual test, `otool -L`, and the descriptor test in its real environment before considering it. Do not infer success from compiler help alone. The installed Apple CLT provides `ld` version 27106.1, but no separate `ld-classic` or `ld64` was found. Apple ld was previously cancelled on this workload, so it is not a proven lower-memory alternative.

A reservation reflecting observed peak is the clearest scheduling candidate, subject to available memory and Warden policy. Compiler/linker flags, source provenance and dependency fingerprint changes must be documented for any retry. This audit used help and filesystem inspection only; no linker, test build or launcher was started or modified.


## Process3D Integration Test Candidate

A real tiny Darwin test built through the existing pinned LLD/SDK selector with `-C strip=none -C link-arg=-S -C link-arg=-x` passed. Its 54,432-byte input object contained `__DWARF`; the executable had no `__DWARF`, measured 806,656 bytes and retained 585 external symbols. The existing `-C strip=symbols` version also passed, had no `__DWARF`, measured 754,416 bytes and retained 120 symbols. Both had the same 655,360-byte `__TEXT` segment. These values establish executable behavior and different symbol handling for the tiny input, not full-test runtime, disk, or memory equivalence. Rustc linker logging is not a comprehensive subprocess trace, so the absence of an objcopy line alone is not proof of process absence.

An optional targeted integration-test mode can reuse `editor-lld-rustc.py`: keep passing its existing `-C strip=symbols` fallback, set an opt-in marker only for `process3d_panels_artifact` and `process3d_interaction_behavior`, and append `-C strip=none -C link-arg=-S -C link-arg=-x` only inside the helper branch after a compatible SDK and LLD pass the probe. The later strip option overrides the original; if discovery fails, the existing fallback remains. Test selection, exact flag ordering and fallback with mocks, and run the actual integration laws before claiming equivalent coverage. No active wrapper was changed.

At inspection the filesystem had 32.82 GiB free. Twenty-five binaries each the size of the observed 1,596,334,624-byte Process descriptor executable would occupy 37.17 GiB; that is a capacity illustration, not a measured total for the actual integration targets. Any cleanup must preserve active outputs and receipts.


## Opt-In Implementation

`PROCESS3D_LLD_INLINE_STRIP=1` enables the linker-side strip only for the Darwin Process3D editor package and manifest, `--test` crates `process3d_panels_artifact` and `process3d_interaction_behavior`. The wrapper sets a private per-process marker and the existing SDK helper applies `-C strip=none -C link-arg=-S -C link-arg=-x` after its successful LLD/SDK probe. With the opt-in absent, on other targets, or if the linker or all SDK probes fail, the earlier compiler argument path remains in force. No workspace launcher was changed.

The fake-compiler test covered both target names, default mode, unrelated test, wrong package, wrong manifest, library, missing linker and failed SDK probes. Tiny actual tests under both target names passed through the full wrapper with `-S` and `-x` in the linker invocation and no `__DWARF` in either result. The actual large integration tests and their memory and disk usage remain unverified.


The subsequent workspace retry was cancelled at `process3d_panels_inspection` under memory pressure. The opt-in now includes that exact third target. The updated fake selection suite passed, and a tiny inspection-named real test linked with `-S -x`, ran successfully and contained no `__DWARF`. The actual large test remains to be verified.


The next workspace run was cancelled at `process3d_panels_catalogue` under severe swap pressure. The existing opt-in now covers all 12 integration target names in the editor manifest, still restricted to Darwin, the exact editor package and manifest, `--test`, and a successfully probed compatible SDK/LLD. A fake compiler checked all 12 in both opt-in and default modes, direct-helper exclusions, wrong package and manifest, an unlisted target, libraries, and both missing-linker and failed-SDK fallbacks. A tiny real catalogue-named test linked with `-S -x`, ran and had no `__DWARF`; this is not a full integration link or peak-memory proof.
