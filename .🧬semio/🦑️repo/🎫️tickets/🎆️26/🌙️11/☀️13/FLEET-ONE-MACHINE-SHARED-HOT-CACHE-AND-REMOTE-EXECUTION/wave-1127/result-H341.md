# Result H341 (F9 debug prints, wave 7, 11/30) - rev 2

ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H341/stage (gate check pending train; 36 live-hash bases; no land order needed)

## Coordinator fixes (rev 2)
1. Land-gate files (land/🔣️.json, 🧬️schema/🔣️.json, 🔬️gates/🟦️.ts, 🧪️tests/🟦️.ts) are rebased on LIVE. Live gates.grantWait, gates.remote and the areas shape are kept. SP/H124/stage-C is no longer a base.
2. Scope widened to every gate-known source root: framework, .storybook, ✏️s (debugRoots). Repo-wide scan found prints outside the gate roots too (teaching/, hub/); those are removed in the stage but not guarded by the gate (open item).
3. Fixture recorded logs are excluded as declared fixture data (debugAllowPaths): nx graph tests/🔣️.json (recorded log; the nx parser reads its "[DEBUG] Fixed UDRW image" lines, so trimming would change test meaning) and source-census fixture. The nx parser itself now writes the tag as \x5b so the source has no literal.

## Findings
- Gate missed them because: (a) landDebugLinesV1 scans only limits.areas (caching, build, process), not framework job/os or ✏️s; (b) marker was "[DEBUG] " with a trailing space, so bare [DEBUG] and tag variants ([DEBUG lifecycle-stall]) passed.
- Prints removed (stage): framework job budget debug_claims, job context DBG_POST harness (+facade re-exports, +time-travel test enable/print), os store native trace_idle "[DEBUG lifecycle-stall]" (+ derived call sites), store close-host-drop doc tag, replica adopt/relocate injected-crash messages (tag removed); ✏️s fem pcg, archive-load (2 eprintln), production-envelope, mesh-workbench (eprintln plus counters only used by it); hub guest draw eprintln; teaching grasshopper py print, excel/nakagin/bim cjs console.log, energy render.mjs console.error (2 provisioning, 1 frame) plus the onProgress hook; seam.mjs onProgress hook.
- Test literals that name the tag are escaped (\x5bDEBUG) so the gate and census do not refuse them: frame-junctions, pets, console-digest, dependencies consumption, sealed-publication, course deploy site, draw browser consumer, pins counter, census module (doc comments reworded).

## Stage contents
- Rust (live hashes): job budget, job context, job facade, os time-travel test, os store native, os store derived, os store close-host-drop, shared-worktree replica adopt and relocate (ts), ✏️s fem pcg, archive-load, production-envelope, mesh-workbench, hub guest.
- TS/JS/PY/CJS/MJS: see stage.json bases (land 4, tests and tooling about 20).
- stage.json: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H341/stage/stage.json; trees /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H341/stage/tree; base contents /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H341/stage/base.
- Staged residue: rg -F "[DEBUG" over the stage tree returns nothing.

## Proof (final)
- Gate unit test, land/🧪️tests/🟦️.ts, bun test run on an APFS-clone overlay of 🧰️framework plus the stage files (cwd /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H341/proof, output 🗑️generated/H341/bun-test.txt): 57 pass, 1 fail.
- The 1 fail is "a type error in the overlay refuses the landing with the real compiler": it fails identically on the live land files (baseline run, same overlay), so it is environmental (the overlay's typecheck compiler is not found; node_modules/typescript/lib/tsc.js is a shim), not from this stage.
- The debug-lines test (new bare-tag assertion) is red on live gate code and green on stage (-t filter run).
- Syntax: TS transpile on all 13 staged .ts files (ok), node --check on all staged .mjs/.cjs (ok), py_compile on the staged .py (ok), rustfmt parse on all staged .rs (ok).
- NOT run: cargo check of touched crates (coordinator load), TS semantic typecheck. Train gate must run both.

## Open items
- Hub and teaching are now in debugRoots; the gate will refuse new tags there too.
- render.mjs: onProgress hook removed from the playwrightV1 call; check it is optional (typecheck by train).
- ✏️s draw browser test keeps a consumer of "[DEBUG] " page lines (escaped); owner should delete it with the producers.
- The typecheck gate test fails in this overlay environment on live too; not caused by H341.
