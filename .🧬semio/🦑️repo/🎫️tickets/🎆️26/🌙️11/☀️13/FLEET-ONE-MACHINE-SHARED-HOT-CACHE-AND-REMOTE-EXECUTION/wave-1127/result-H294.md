ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H294/stage-A (gate check pending (train); typecheck by the train's gate). Land order: stage-A, then stage-B (independent, new files only). stage-A edits files that H87/stage-heal also bases on (buildscript/🟦️.ts): land with --rebase after H87/stage-heal.

# H294 result: W16 portable build scripts (continues H99)

## Before (live log .cache/b/r/m/u/x/offload.jsonl, 11-24 to now, 9546 rows)
- 627 offload declines reason not-portable on 71 crates. Build-script related: 469 spawns-process, 38 host-probing, 29 DEP_PRETTYPLEASE02_VERSION, 27 CARGO_MANIFEST_LINKS, 14 ENSURE_NO_PANIC, 13 ICU4X_DATA_DIR, 4 DEP_ZSTD_INCLUDE, 1 host-library-path = 595; rest are mutation-derive reads (32) and linker flags (9), not build scripts.
- Workspace-owned build.rs: 7 (wgpu + 6 hub components); all hermetic (an include! adapter, or a TARGET-guarded link arg).

## Classification by what makes them non-portable (python oracle H99/inventory.py over the 92 registry scripts, weighted by live declines of 587 mapped)
| family | declines | fix | after stage-A |
|---|---|---|---|
| rustc --version probe (serde, serde_core, zmij, quote, crc32fast, target-lexicon, object) | 278 | stand-in rustc answered from the keyed -vV text | portable |
| hermetic but the old text rule saw a marker (prettyplease, wit-bindgen-rust, rayon-core, getrandom) | 63 | verdict by what is asked, not by text | portable |
| target-guarded spawn (libc freebsd-version) | 43 | guard on CARGO_CFG_TARGET_OS | portable |
| probe lib version_check (generic-array, slotmap) and unset-variable reads (libm 14, icu 13) | ~45 | keyed absent / version stand-in | portable |
| compile probe (proc-macro2 43, anyhow 26, thiserror 23, io-lifetimes, rustix, cap-*) | 123 | toolchain-bound key (shared through the cache between identical toolchains); NOT offloadable | still declined (declared reason toolchain-compile-probe) |
| host-bound (wasmtime*, zstd-sys native lib; git revision; ring assembler) | ~45 | declared bilingual reason | still declined, now with a named reason |
Expected not-portable build-script declines: 595 -> about 168 (123 compile probes + ~45 host-bound with declared reasons). Measured only by the model; live counts change after landing and a fleet run.

## What the stage does
- stage-A (7 live files + 9 new): H99 restaged on live (patch applies without fuzz; bases hashed), plus a Python oracle for the probe class (new tests/🐍️.py, independent of the TS verdict) and a fixture for a workspace TARGET-guarded build.rs. Law: a build script declares its inputs and never probes the host; the closed policy is 🧭️probe/🧬️schema, every decline names a declared bilingual reason.
- stage-B: unit limits (new files only; not wired to the preflight, H90 must call planUnitLimitsV1), tests 4/4.

## Proven on workers (proof overlay under the ticket, slot 3, parallelism 1)
- stage-B limits tests: g1-m10 4 pass 0 fail.
- probe tests (6 tests incl. new Python oracle, 23 fixtures, shell stand-in vs real rustc, two simulated hosts one key): g1-m14 6 pass 0 fail (first run), g1-m10 6/0 after adding the workspace fixture.
- offload tests (build-script offload cluster): g1-m10 12 pass 0 fail.
## Never ran
- typecheck (train's gate); stage-A end to end on a real fleet build; compile-probe offload (needs worker toolchain property in offloadCommandPlatformV1: workers with equal rustc -vV digest; design: add a toolchain digest property to the command platform and require it for needs-toolchain verdicts); gismap tiles carve (H99/gismap-tiles-carve.patch: Cargo.toml dev-dependencies of the crate, lock file entry needs a cargo check on a worker; not staged, manifest slot rule).
- No overlap with H287 (it has no result file; I touch no path-remap file).
