# The stdio component final link: killer, cause, fix (2026-11-30)

## Killer
The host warden, not the compiler or jetsam. `~/Library/Caches/semio/host-capacity/warden/cancelled/37681.1001c5dc.json` and `alarms.jsonl`: 20:01:26, action `cancel`, reason `danger`, trigger `compressed`, kind `local-unit`, pid 37681, `rustc --crate-name semio_hub_stdio_component ... --crate-type cdylib -C opt-level=s -C lto=thin -C codegen-units=16`, 6471 MB resident, grant 768 MB. Host at that moment: available 3040 MB (danger line 819, guard 1638), swap-out 273 MB/s, pressure `critical`. The pool child 38750 (1267 MB) was cancelled in the same tick. The build log reports the same as SIGTERM (exit 143) at 6.34 GiB.

## Cause
The final link of the cdylib ran under the `prototype-component` row (`lto: thin`). A thin LTO final holds the bitcode of the whole closure in the compiler; the stdio component links all nine stdio dialect apps (`StdioApps`) and their framework closure (about 1530 units). The same mechanism measured 5519 MB for the sourcing final (ticket SOURCING-END-TO-END, `hub-component-carving.md`) and 4108 MB for the gis final (warden report at the 4096 MB final ceiling). The row had no other excess: `debug 0`, `strip symbols`, `incremental false`, `opt-level s`, `codegen-units 16` already.

## Fix (schema-declared profile, no env, no raised limit)
`Protocol.leanCompositions.prototype` of the Cargo profile schema (`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🧬️schema/🔣️.json`) gains `semio-hub-stdio-component` and `semio-hub-gis-component` (both were already in `leanCompositions.release`). Their prototype pass then resolves to `component-lean`: `opt-level s`, 16 codegen units, no debug info, no incremental, `lto off`; `wasm-ld` only gc-sections the closure. The lean row has its own profile key, so the stale thin peaks do not apply to it.
Option (a), splitting the stdio component along dialect families, was not needed: the final is not the size of the entry crate but of the thin-LTO bitcode held at link time, and the established policy for exactly this class (bim, draw, flow, norm, procedural, sourcing) is the lean row. The generator `🧩️composition/🟦️.ts` and its output are untouched.

## Expected peak
Measured precedent: sourcing final 5519 MB (thin) to 2523 MB (lean), a factor of 0.46 (4450 to 2523 on the rerun). Stdio reached at least 6471 MB (a lower bound, it was cancelled) so the lean final is expected at about 2.9 to 3.3 GB, under the 4096 MB final budget and under the 3.9 GB headroom the fleet showed; gis from 4108 to about 1.9 to 2.3 GB. Not measured here (no builds started).
Cost: lean and thin rows differ in the rlib flags of the wasm closure, so the next launch recompiles the closure of both components once under the lean key; both share it.

## Tests
- `🎚️mode/🦀️profile/🧪️tests/🟦️.ts`: new test "the gis and stdio component finals link under the lean prototype row" (each alone and together resolve to `component-lean`, `lto off`, `debug 0`, listed in the prototype list). 15 pass.
- `🎚️mode/🦀️profile/🧪️tests/📥️consumption/🔣️.json`: the rendering row of the prototype gis request now expects `lto: "off"` (was `thin`). Consumption suite: 25 pass, 2 fail. The 2 failures (constraint inventory digest of `✏️s/🔌️plugins/✒️writer/🗿️artifacts/✒️writer/Cargo.toml`, and a constraint count 103 against 100) concern package opt-level constraints that a concurrent change added; they do not touch `leanCompositions`.
- The precedence and arguments suites failed with "Build test receiver admission closed" / "Previous build test law remains unsettled" (pinned-Cargo laws that need the build-test receiver), unrelated to this change.
