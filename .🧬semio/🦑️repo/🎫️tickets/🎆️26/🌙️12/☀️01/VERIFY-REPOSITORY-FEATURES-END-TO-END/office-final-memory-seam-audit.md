# Office Final Memory Seam Audit

The warm Office log reports `semio_hub_stdio_office_component` estimated at 9,951 MB with 5,466 MB available and a 2,458 MB margin; this is an admission prediction, not a phase-specific measurement. Cargo metadata identifies this component as a `cdylib`. The earlier 3.58 GiB SIGTERM observation identifies `semio_hub_stdio_office` as `--crate-type lib`; it is a separate rustc compilation, not a measurement of rust-lld or wasm-component-ld. The inspected logs do not establish which process or phase dominates the current component peak.

`.cargo/config.toml` sets wasm32-wasip2 rustflags to `-Z threads=0` and the authored max-memory and stack-size linker arguments. Unit-cache `🧵️threads/🟦️.ts` and `🧬️schema/🔣️.json:280–282` automatically append `-Z threads=1` when a measured/carved unit peak exceeds the library budget or the warden reports guard/danger or less than guard free. This is a front-end thread control, not a linker thread setting; the available evidence does not establish whether the current unit receives the override. Profile package overrides exist for unrelated native BIM crates, but no Office-specific measured setting was found.

The native-build compiler-configuration admission schema has a closed `-C` whitelist including only the authored wasm `--max-memory` and `-zstack-size` arguments; it does not include a linker `--threads` option. The offload path also admits only those wasm link arguments. A manual linker flag would therefore need a real supported configuration change and phase-specific evidence, not an immediate supported recovery. No tested low-memory final-link seam or valid-output configuration is demonstrated by the inspected data; changing flags would invalidate the relevant compilation fingerprint and needs an admitted measurement plus output/behavior verification. No build, policy override or source edit was performed.

## Current final compiler process

The warm retry reached 777 completed units and waited for the 9951 MB estimated final. After the managed solo fallback, the compiler started locally. A process-tree sample showed the real rustc child for `semio_hub_stdio_office_component` running with RSS 1,139,152 KiB at 40 seconds elapsed; no linker child was present at that sample. This is a point measurement before publication, not a phase peak. The native XLSX retry remains queued independently.

## ThinLTO observed in the live final

A one-second macOS sample of the live final rustc process showed all 65 samples on its linking thread in `do_thin_lto`, `LLVMRustCreateThinLTOData` and LLVM module summary parsing. The actual rustc command specified `-C opt-level=s -C lto=thin -C codegen-units=16`. This attributes the sampled work to Rust ThinLTO before an external linker child, without establishing the memory peak of the entire final.

The repository already owns a lean prototype component configuration with LTO off and a separate memory-history key. Office is now included in that prototype list. The release row retains ThinLTO. The neutral profile fixture reproduced the prior prototype disagreement and passed after the configuration edit. SQLite read both expected flags, and an independent TOML parser verified the matching rendered Cargo options. The in-flight build still uses its original ThinLTO settings. No lean Office build or browser verification has run yet.

## ThinLTO run cancelled and lean retry submitted

The actual Office component-pass profile resolver, with the package name read from its Cargo manifest by an independent TOML parser, now returns `prototype+lto-off` for prototype and `release` for release.

The in-flight ThinLTO run exited before publication. Its final was terminated by SIGTERM, and the build report recorded 7.32 GiB resident at the unit peak. The warden separately measured the rustc child at 4261 MB against its 768 MB attributed grant and recorded critical pressure with 185.95 MB/s swap-out. The distinct measurements cover different observations. The wrapper exited 1 without starting browser replay. The standard registered Office build has been resubmitted under the authored lean prototype policy, with publication still required before replay. The native XLSX run obtained its 1536 MB orchestration grant at 6784 MB available and entered its build script. Neither run has a test or publication verdict yet.

## Lean Office Wasm compilation started

The lean retry completed native descriptor provenance, staging and consumption. The Wasm pass admitted all 723 source units and started compilation. The status sample reported 144 units compiled and 126 reused. The native XLSX command continued independently and admitted typed_path in solo mode after its grant-growth timeout. The Office wrapper is still awaiting publication before starting Chromium. Neither build has a terminal verdict.

## Lean build fleet tail

The lean build reached 640 compiled and 137 reused units. At the first process-tree sample its three outstanding wrappers were retained command, reactor receiving completed, and plugin job. The next sample showed one remaining fleet wrapper for plugin job, and the managed log showed the other units in local admission wait because of host warden pressure. This demonstrates that fleet work can move to local scheduling without restarting the build. The native run also progressed through plugin job and continued with plugin tool-run dependencies. The final Office unit and both native suites remain pending.

## Active lean compiler arguments

The active Office Wasm Rust compiler processes for the IDML apps, DOCX base and XLSX library all ran with opt-level=s, lto=off and codegen-units=16. The managed runner recorded the IDML unit in the prototype+lto-off history and reached 768 compiled and 137 reused units. This verifies the active retry uses the intended lean profile. The outer Office final unit has yet to start at this observation. Publication and browser verification remain pending.

## Lean final waits on prior warden history

The lean build finished the Office assembly library and entered the final component wrapper with opt-level=s, lto=off and codegen-units=16. After 775 compiled and 137 reused units, the managed runner reported a hold based on an earlier warden cancellation. In this sample it requested 5326 MB with a 2458 MB margin and had 5821 MB available. The final compiler has not started under the lean policy at this observation. Browser replay remains pending. The native run advanced to ZIP schema and mutation crates.

## Lean final compiler started locally

The managed broker released the hold and started real final rustc PID 38912. Its live flags were opt-level=s, lto=off and codegen-units=16. The managed status showed the final as the only local Office unit, at 2.4 GiB Rust RSS in one sample and 1.3 GiB in a later sample, with 3.2 GiB charged in the later sample. These are point measurements. There is no final-link result, staged component or verified browser replay yet. See [the hold audit](warden-hold-audit.md) and [the compiler identity audit](compiler-cancellation-identity-audit.md) for why the prior cancellation was considered.

## Active lean code generation

A one-second sample of the live lean final rustc showed the main thread waiting for codegen-unit messages and a worker inside LLVM module optimization. The sample reported 3.6 GiB physical footprint and 3.7 GiB footprint peak so far. The previously measured ThinLTO run had reached cross-unit module summary parsing. In this lean sample external linking and publication had yet to begin. The managed runner subsequently reported 3.8 GiB charged and the same final rustc remained live.

## Lean component linked

The managed Office Wasm build exited its compile and link pass with status 0 and one linked component. It recorded 777 units in 3253 seconds. A late rustc sample showed the optimizer still active before link, with a 5.4 GiB physical-footprint peak at that observation. The wrapper is now in the separate component stage and is waiting on the descriptor-emitter artifact lease. This proves link success. Browser publication and replay are still pending. The native run passed the former XML snapshot facade build failure and compiled XLSX base mutations.

## Guest descriptor refused array-creation action

The lean component linked, and the descriptor emitter executed owned describe on the linked Wasm. Guest app assembly then trapped with app-definition.interactive-job-classification for framework.window.table:create-array-formula. The managed caller and replay wrapper both exited 1. Publication and Chromium replay did not start. The replay source witness now explicitly requires the shared XLSX base editor and main table definition, and the focused provenance test passed. The descriptor route must pass on a rebuilt artifact.
