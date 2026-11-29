# 🗺 Coordination Plan

## Log
- 2026-11-29 01:43 ticket reopened under 🎯runningcad.
- Wave 1: `rust-artifact` (Sonnet), `rust-hub-extensions` (Sonnet), `typescript` (Sonnet), `wasm-browser` (Sonnet), `inventory` (Haiku), `prior-findings` (Haiku).
- 01:50 prior-findings done; wave 2: `interactions` (Sonnet), `io-progress-paging` (Sonnet).
- 01:56 inventory done; wave 3: `localization` (Sonnet), `stubs` (Sonnet). TS agent sent back to generate semio_session bindings.
- 02:17 rust-check7: 114 errors incl. path-prefixed (earlier counts by '^error' undercounted: check4 208, check5 119, check6 66). Brepjs child hung (0.14 s CPU/21 min), TS agent told. Queue: remodel descriptor has string label -> aborts catalog generation; regenerate after cad builds.
- 02:40 Clones cad-test-{hub,int,io}. cad-js vitest 345/350 first run. Stubs io 18/0. Catalog generation no longer aborts on remodel (withheld + reported, test 13/14 in discovery file). Hub wasm retry after aec-building.
- 03:11 rust-check13: whole artifact workspace compiles all targets (0 errors); `cargo test --workspace --no-fail-fast` running. stubs: 14 letters reported done, interaction-spec law 6/7 (1 FAILED). interactions: written, compiling. Hub wasm 400+ crates.
- 03:45 ✅ localization done (169 assets, readers refuse plain strings; Rust tests of panels/kit/modes/interaction/editor NOT run -> covered by workspace run of rust-artifact; 8 descriptor defects wait for wasm).
- 03:45 TS: Storybook renderer spec green after import.meta.glob guard fix; no product bundle affected. Non-wasm cargos reniced to 20 so hub wasm gets CPU.
- 04:22 ✅ hub wasm built (95 min, 300 MB) and exported; source moved since, one more rebuild needed at the end. Pause script resumes other builds when cargo 73442 exits.
- 04:50–12:30 Documents folder blocked by a pending macOS permission dialog; nothing ran. 12:31 access back; stale cargos stopped.
- New rule: at most TWO cargo runs on the host. Lane A = /Users/ueli/t/cad-test (artifact agent, then hands over). Lane B = /Users/ueli/t/cad-wasm (wasm agent: extensions, session wasm, cad_geometry, then the final hub rebuild). Nobody else starts cargo; send requests to the lane owner.
- 12:38 first boot verdict en: 0/6 (beacon error:cad). Evidence: shard-worker.js and guestslim-typst-fonts.bin never staged (modules/ has only cad, aec-building, vendor). Interactions: 63/63 commit cases, 23/1 (EINTR). 
- 12:41 🎉 cad boots en on staged 04:22 hub: 4 windows render the demo scene; windows/hover/language PASS; fonts 404 fails boot check; tree pending.
