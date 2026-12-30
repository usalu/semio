# ⚡️ Load size and runtime speed audit (read-only, 2026-12-24)

This is a read-only audit. I changed nothing in the repo and wrote only four small parsers to the scratchpad. Most timing numbers come from the earlier notes. I could not run a browser or a served origin, so anything about compile or download time is an estimate.

## Corrections (SPEED agent, 2026-12-24; they override the text below)

- **Park fixes:** not merely "not in code": they are in no commit either. The "98 % busy after settling" reading is from 12-13; on 12-14 `📓️typed-spin-wake-1214.md` read a flat clock count after settling, on a tree that had park code which is gone now. Today's state after settling is **unmeasured**.
- **Ranked 7, packed-manifest probe:** once per worker realm, not once per core. The packed loader is not in the second-build base nor in the build being made, so it costs that build nothing.
- **Ranked 8:** "port the park fix" is unsafe as written; a first ring park deadlocked and was rolled back (`📓️slow-eval-cadence-1214.md`).
- **Ranked 12:** the quadratic census is confirmed; patch in `speed-next/`.

## 1. What the browser loads before 2D or 3D is interactive

Paths are under `/Users/ueli/Documents/semio/` unless shown in full.

| Order | Step | Evidence |
|---|---|---|
| 1 | Shell JS (`PlayShell`, ui-react, globals) | `🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/🟦️.tsx` |
| 2 | Click an editor, then `prepareEditor`: fetch `🔣️site.json` (no-cache), register `sw.js`, wait for `controllerchange` | `🟦️.tsx:24-41` |
| 3 | `downloadFiles(firstLoad)`: a **sequential** `for` loop with `await` per file, each fully fetched and written to Cache Storage. Progress counts only `firstLoad` bytes. | `⬇️download/🟦️.ts:13-35` |
| 4 | Editor renders only after step 3 resolves | `⚛️site.tsx:106` (`<Download … prepare>`) |
| 5 | Frame worker mounts boot-plan plugins in a **sequential** loop with a macrotask between each | `📺️renderer/…/🎞️frame-worker/🔌️boot-and-plugins/🟦️.ts:30-46` |
| 6 | Renderer wasm fetch and `compileStreaming` (not parallel with the downloads) | `…/🎞️frame-worker/🔌️boot-and-plugins/🟦️.ts:63-82` |
| 7 | Shard worker for the procedural actor: packed-manifest probe, then the `.gz.bin` from the SW cache, `DecompressionStream("gzip")`, `compileStreaming` | `🧵️shard-worker-source/🔌️actor-loading-and-replies/🟦️.ts:135-143`, `📦️distribution/🗜️packed/📥️loader/🟦️.ts:23-31` |
| 8 | Jco glue `semio_hub_procedural_component.js` (832 KB) instantiates core, core2, core3 | `modules/🌀️procedural/semio_hub_procedural_component.js` |

Points that matter for speed:

- **One core serves both editors.** One cdylib (`🌎️hub/🧩️compositions/🌀️procedural/🧩️component/📦️packages/🦀️rust/Cargo.toml`) holds the `generation2d` and `generation3d` playground variants. Both editors list `"procedural"` in `firstLoad`. The 2D editor therefore downloads and compiles the 3D code too, which is the largest structural cost.
- **Per editor, `firstLoad` is:** 2D = `procedural` + `flow-extension-draw` + flow engine assets; 3D = `procedural` + `flow-extension-brep` + `flow-extension-math` + engine assets. The build puts cores first and engines last (`📜️script.ts:116-131`).
- **Not counted in the progress bar:** `Cargo.toml` line 20 has `depends-on = ["flow"]`, but `flow` is not in any `firstLoad` list. The flow core (334 MB raw, about 50 MB gzip per your figures) may therefore be fetched during boot outside the progress meter. This is the largest open question; it needs a browser network trace to confirm.
- **Streaming compile is already in place** for the cores. The download-then-read-from-cache step, however, means nothing compiles until all downloads finish.
- **Cache reuse works:** `cache.match` skips files already held (`⬇️download/🟦️.ts:21`), so the 3D editor reuses the procedural core after 2D.
- **Packed-manifest probe on every core load:** `readManifest` fetches `/🧾️packed.json` with `no-cache`, bypassing the SW cache. The static build never emits that manifest, so each core pays a 404 round trip. A network failure there would throw rather than return null; I did not verify this at runtime.
- Extension cores (`flow-extension-*`) and the flow engine are not in the prototype cache, so their sizes are unmeasured here.

## 2. Why the cores are large

Measured by parsing the wasm sections (scratchpad scripts, streaming, under 100 MB resident):

| Section | Procedural core (219,383,839 B) | Flow core (334,148,809 B) |
|---|---|---|
| Code (10) | 200,734,102 (91.5%) | 312,010,006 (93%) |
| Data (11) | 17,140,483 (7.8%), two binary segments of 9.9 MB and 7.3 MB, unidentified | 20,009,483 |
| Types, elements, other | about 1.5 MB | about 2 MB |

- **Function count and size (procedural):** 609,564 functions, median 115 B, mean 327 B. The 39,560 functions of at least 1 KB hold 50.9% of code bytes. Only 513 functions reach 10 KB or more (4.8%).
- **Duplicate bodies:** only 4.5% (9.0 MB) are identical copies, so function-merging is not the lever. The size is many distinct monomorphized generics and features.
- **Crate attribution is not recoverable:** the name section is absent (`strip = symbols` for component role). Source-path strings in the data section yield 181 paths, 102 of them rustc std, so no reliable per-crate ranking.
- **Profile facts:**
  - Both `procedural` and `flow` are in the `lean` component list (`🔣️.json` `componentLinks.prototype.lean`). Release defaults to lean too.
  - Lean component settings: `opt-level s`, `codegen-units 16`, `lto off`, `incremental false` (`…/🧬️schema/🔣️.json` lines 541-550).
  - `prototype` versus `release` changes only `debug-assertions` and `overflow-checks`, which are on for prototype (`🦀️.rs:179-180`). The receipt confirms `profile: prototype`.
  - `thin` LTO is set only for non-lean components (`prototype-component`), so the 219 MB core gets no LTO at all.
- **Gzip ceiling:** the browser's `DecompressionStream` supports only gzip and deflate, so level 9 is already the transfer ceiling.

## 3. Interaction hot spots and what is not in the code yet

| Recommendation from the notes | In code now? | Evidence |
|---|---|---|
| Park the post-settle spin: exclude the minimum fuel charge from the quiet test and park after N silent units | **No.** `TYPED_OPERATION_MINIMUM_CHARGE` and `unmoved-ledger` do not exist. `original_lifecycle_step` still does `if cx.fuel_remaining()==fuel{cx.consume_fuel(1)}` (`…/🏛️ownership/⚠️failure/🦀️.rs` around line 82). | `post-settle-spin-1213` |
| Quiet slice cap of about 1 ms | **No.** `QUIET_TURN_SLICE_US = 8_000` (`…/⏱️quiet-slice-turn/🦀️.rs:5`) | `hop-latency` |
| Park resolve until woken | **No** (the note itself says it was not implemented) | `hop-latency` |
| Warm FlowHost across ticks | **No.** `host_with_session` still clones the snapshot per call (`…/🖥️host/🦀️.rs:95-101`), called per tick at `🧵️preview-eval/🦀️.rs:257`. | `turn-cost-1213` |
| Batch or chain the finish/publication steps | **No evidence of change** (27-81 steps per tick) | `turn-cost-1213` |
| Remove the repaint double parse and the quadratic blocked-port projection | **No.** Both are still present (`…/🚦️eval-status/🦀️.rs:123` and `:172`). | `profile-1213` |
| Release-mode constant-factor experiment (`G3D_NATIVE_BUILD_MODE`) | **Not wired.** The variable does not appear in the tree. | `hop-latency` |
| Quoted file paths for the reactor loop | **Stale.** `reactor/runtime/ops/typed-operations/` does not exist; the quiet loops are now in `…/🔄️turn/🌀️poll-kernel-turn/🦀️.rs:68,114`. | — |

Not re-verified: the phase ledger and `memoized_evaluation` that the notes mark as done.

## Ranked speedups (estimates are marked est.)

1. **Split the procedural core into a 2D core and a 3D core.** Gain: est. 30-50% less first-open download and compile per editor (no per-app size split is available, so this is a guess). Evidence: one cdylib with two playground variants; both editors list `procedural`. Files: `🌎️hub/🧩️compositions/🌀️procedural/🧩️component/📦️packages/🦀️rust/Cargo.toml`, `🏢️…/🌀️procedural-site/🔣️.json`. Risk: high (composition, shared state, build graph).
2. **Turn off debug-assertions and overflow-checks for served components.** Gain: est. 5-15% less code, est. 5-20% less per-turn CPU. Evidence: `🦀️.rs:179-180`, receipt `profile: prototype`. Files: the profile `🦀️.rs` and `📜️script.ts` (site build mode). Risk: medium (overflow wraps silently; keep a checked build for tests).
3. **Enable thin LTO and `codegen-units 1` for the lean component profile.** Gain: est. 10-25% smaller core and some speedup; build time rises a lot. Evidence: `…/🧬️schema/🔣️.json` lines 541-550 (`lto off`, cgu 16), lean list. Risk: build time on the 16 GB host.
4. **Verify the flow dependency and count it in the progress meter, or prefetch it.** Gain: up to the full flow core (about 50 MB gzip, your figure) if it currently lands after the editor shows as ready; unknown until traced. Evidence: `Cargo.toml:20`, `firstLoad` without `flow`. Risk: a bigger first download if prefetched; run a trace first.
5. **Overlap downloads with compile and boot.** Stream the first core into `compileStreaming` while writing the cache copy (tee), and start the renderer wasm and shard-worker creation during the downloads. Gain: est. 10-30% less first-open wall time. Evidence: download completes before render (`⬇️download/🟦️.ts`, `🟦️.tsx`). Risk: medium (cache integrity, retries).
6. **Download `firstLoad` files concurrently (2-3 in flight).** Gain: est. 5-20% of download wall, more on high-latency links. Evidence: sequential loop in `⬇️download/🟦️.ts:13-35`; packed loader already uses `parallelParts: 3`. Risk: low.
7. **Skip the packed-manifest probe on the static host.** Gain: one round trip per core (est. 50-300 ms each). Evidence: `📦️distribution/🗜️packed/📥️loader/🟦️.ts:23-31`. Risk: low; check the offline case.
8. **Port the park fix for post-settle spin.** Gain: removes roughly a full core of CPU after settle (measured 98% busy; 4.5-4.7 s per 511-poll crossing every 5 s). Evidence: `post-settle-spin-1213`; the unfixed fuel charge in `original_lifecycle_step`. Risk: medium (a missed wake would stall work); needs law tests.
9. **Find and cut the silent flow-resolve units.** Gain: potentially the dominant per-hop cost (about 50 s per hop measured), but unknown until phase-tagged counts exist. Evidence: `✏️editor/🧵️retained/📬️resolve/🧵️job.rs` (`for _ in 0..512` at line 100), about 9 µs per silent unit. Risk: medium; needs one instrumented rebuild (notes estimate 60-85 min).
10. **Warm FlowHost across ticks.** Gain: est. 20-40% of per-tick host cost (native host build plus evaluate is about 70% of wall). Evidence: `host_with_session` clone per tick. Risk: high (close ladder; a live FlowHost cannot be dropped).
11. **Chain or skip the finish/publication steps.** Gain: est. 30-50% fewer turns per tick. Evidence: `turn-cost-1213` (turns 90, 10, 36; finish phase 27-81 steps). Risk: medium.
12. **Remove the repaint double parse and the quadratic status projection.** Gain: est. 5-15% per repaint. Evidence: `🚦️eval-status/🦀️.rs:123, :172`. Risk: low.
13. **Measure `opt-level z` against `s` on the lean profile.** Gain: est. 5-10% smaller; speed cost unknown. Evidence: lean settings. Risk: low (a measurement only).
14. **Lower the quiet slice to about 1 ms for silent units.** Gain: fairness for co-resident actors; no CPU saving (per the notes). Evidence: `⏱️quiet-slice-turn/🦀️.rs:5`. Risk: low.
15. **Build one unstripped attribution variant** (`strip none`, line tables) to get per-function names. Gain: none directly; it is the enabler for item 1 and for any future size work. Evidence: component role forces `strip = symbols`. Risk: none.

Scratchpad scripts used (read-only): `/private/tmp/claude-501/s/634699427653/scratchpad/wasm_sections.py`, `wasm_code.py`, `wasm_dedupe.py`, `wasm_data.py`.
