ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H309/stage-1 then /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H309/stage-2 then /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H304/stage-1 (gate check pending (train)); H287 stages NOT compile-proven (see below)

## Proven on workers through the real fleet gate overlay (T/🧰️scripts/H315/fgate.sh, staged files at their real paths)
- H309/stage-1: land tests passed (g1-m01); typecheck passed (g1-m11, 13 files).
- H309/stage-2: custody test passed 5/5 (g1-m01) after fixing the test: the declared state dir is limited to 120 chars (machine-state schema), the worker artifact path made the old test state 132 chars so the declaration was ignored; the state dir now comes from tmpdir. Typecheck passed (g1-m01).
- H304/stage-1: rust-change, ownership, checkout-test, need-admission, need-placement tests passed (g1-m01/03/08/11); typecheck passed (g1-m08, 29 files).
- Fixed in H304/stage-1: need schema had the cargo class beside classes; moved into classes, Class enum gains cargo.
- Land order: H309/stage-1 (rebase over H288/stage-1 if that lands first), H309/stage-2, H304/stage-1.

## H287 compile table (overlay ~/.l/3f08/w-bbbbbbbbbbbb, repo cargo check)
- framework (compiler-resources, value-derive-resources): ok. flow (package_asset): ok.
- hub: not H287: ingress gate "Rust crate Source boundary exceeded" semio-framework-3d-brep-boolean 4052/4000 active lines (live crate, gate not bypassed).
- root (job 0) and playground (job 3 of the old driver, pid 58574) have run 1.5 h concurrently in the same overlay, no verdict; no compile error seen. 37 other workspaces never started (each 10-90 min under load). Not proven: H287 stages COMPILE-PROVEN not claimed.
- Verdicts append to W/🗑️generated/H309/driver.log (old driver still alive, one job at a time); jobs: T/🧰️scripts/H309/drive.sh, T/🧰️scripts/H322/one.sh N.

## Never ran
- RCF probe through #[path] ownership (needs cargo in a land overlay with H309 builder fix landed; live builder still lacks it).
- Cleanup left to the next lane: T/🧰️scripts/H322/proof, T/🧰️scripts/H304/proof, W/🗑️generated/H309, overlay ~/.l/3f08/w-bbbbbbbbbbbb after the driver ends.
