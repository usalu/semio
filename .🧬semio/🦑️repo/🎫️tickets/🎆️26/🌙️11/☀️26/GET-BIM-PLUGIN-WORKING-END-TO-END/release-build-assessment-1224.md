# 📦️ Release or prototype for the published BIM component (2026-12-24, ccx)

Read-only assessment; nothing built. Figures from recorded logs and unit history, the rest marked estimate.

## Recommendation: prototype

## Cache reuse
- BIM workspace closure 1140 crates (manifests and `#[path]`, approximate): against the 1223e snapshot `~/.l/3f08/c/ab8fd3a47a13`, 367 changed directly, 1067 with reverse dependencies, 79 new, 73 unaffected (6 %), no BIM crate among them. `semio-framework-trace` alone reaches 1055.
- Estimate: prototype reuses at most about 150 of about 1180 units, release no wasm unit. 1.2–2.5 h prototype, release 10–25 % more (basis: components-145.log 790 units in 29.6 min, components-150.log 402 in 41 min).

## What release changes
- Debug assertions and overflow checks off. LTO off and "s" stay.
- Release applies only the wasm constraint rows and does not inherit `profile.dev`: trace, kernel, async, async-timer, hash, io-base64, io-failure-owner, job-context-ledger, pack-json-output-receiving, value-native-decoding-loan, actor, actor-input, actor-input-wire, guest-contract drop from opt 3 to "s"; serde and serde_json lose their dev opt 3. Release could be slower on decoding. Not measured.
- Arithmetic that traps today would wrap. Decode and store code mostly uses checked or saturating forms, some plain `+=` remain; not audited.
- Guest `debug_assertions` branches: only actor/retained-turn/context/🦀️.rs:54 (error text).
- Bug in any release build, confirmed by reading (ccx and live): wgpu Shell `🧩️session-and-topology/🦀️.rs:57` removes the token inside `debug_assert_eq!`. Probably not in the BIM component (not checked).
- Hosts pick the component folder by `env!("SEMIO_BUILD_MODE")`: a prototype host does not find a release component.
- For release: `🖨️describe/🧩️component-stage/🦀️.rs:34` names it the shipped profile.

## Script changes for release
- snapshot-build.sh: `SEMIO_BUILD_MODE=release`, `--profile release` on both describe lines, export `CARGO_BUILD_JOBS` and `SEMIO_COMPILER_PARALLELISM`.
- component-collect.py: take wasm and rlibs from `/release/` paths only.
- release-component-build.sh: add the `DIRECT_BUN` fallback, the exit-143 retry, a job limit.

## Memory (16 GB host)
Highest recorded prototype peaks: bim-model-snapshot 3976 MB, component link 3965 MB, IFC4 catalog entities 3770 MB, semio-hub-bim 3280 MB, capped crates up to 1632 MB. 1223e succeeded with JOBS=2 (one grant grew to 4640 MB). JOBS=1 if anything else runs. Capped crates at "s"/16 units: unknown.

## Unverified
Release descriptor and link, release speed, release output paths, release peaks, overflow audit, `planb-serve.sh --module` with a release component.
