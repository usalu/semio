ready to land: /Users/ueli/semio-wave-sp/1203/S2/stage (stacked on S1: carries S1's 11 files unchanged plus 7 more; land after S1; no gate run here, train checks)

# S2: portable build-script run entries (worker theme 9, second half)

## Measured first (real Cargo 1.94 / nightly-2026-07-20, real wrapper, `SEMIO_UNIT_CACHE_BUILD_SCRIPTS=on`, scripts in `/Users/ueli/semio-wave-sp/1203/S2/measure/`)
Workspace of 4 crates, `mid/build.rs` writes `gen.rs` (names `CARGO_MANIFEST_DIR`), a binary, and prints `rerun-if-changed=<abs>/data.txt`, `rustc-env`, `rustc-link-search` with absolute checkout paths. Built at `co-a/ws`, `co-b/deeper/ws`, then `co-c/ws` after `co-a` was deleted, one cache, lanes outside the checkouts. Lookup log rows `build-script-run:mmid`:
- Before (S1 base): a miss, b "local-hit", c miss. The key is already portable (same key in all three); the entry is not. The b "hit" is WRONG: `gen.rs`, the `cargo:` lines and the rerun facts of b name checkout a (`.../co-a/ws/mid/data.txt`), and the fact path points at a's file, so an edit in b's `data.txt` is never seen while a exists; once a is gone, the same entry misses (c). Correct hits: 0 of 2.
- Before, lanes and checkouts under one parent (as in the first run: `measure/lane-a` beside `measure/co-a`): every run is "not-cacheable" (`script-bypass`): the foreign-lane guard `foreignLanePathV1` matches `<parent>/co…` as another lane because roots were never tokenized before the check. Correct hits: 0.
- After: a miss, b local-hit (own paths in `gen.rs`, stream and facts), c local-hit with a deleted. Correct hits: 2 of 2.

## Fix (at the source, wired into the real call sites)
- `💾️store/🟦️.ts`: `buildFactsV1`, `lookupBuildRunV1`, `publishBuildRunV1`, `restoreBuildRunV1`, `buildRunNeutralV1/RestoreV1` take `roots`; declared paths, environment values, text OUT_DIR files and both streams are stored with the checkout roots as tokens (after the output and lane tokens) and localised on lookup / restore; the foreign-lane guard runs on the tokenized text. `checkoutPathsV1`: a binary output naming a checkout (cwd / workspace root, any spelling) makes the run uncacheable (never tokenized inside opaque binaries); tool roots (Cargo home) stay as before.
- `🏗️buildscript/🟦️.ts` passes `roots` at the lookup, restore and publish call sites; `📦️run-wire/🟦️.ts` `unpackRunV1` now stores the fleet's portable run as is (no localising, `roots` parameter removed); `🛰️fleet/📥️adopt/🟦️.ts` call updated. Local, spool and fleet entries are one form. No compat layer: old raw entries never match tokens and age out; keys unchanged.
- Fail-closed: env value, declared file byte, package tree byte (build.rs) or a missing declared file stay a miss.

## Proof (bun, nice 10, one process, land overlay of live + S2 stage, `RUSTUP_TOOLCHAIN=1.94.0-aarch64-apple-darwin`)
- New `🏗️buildscript/🧪️tests/🗺️roots/` 8/8: 9 text vectors + 7 binary vectors (`🔣️.json`, en/de description), independent Python oracle (`🐍️.py`) equal to TS and fixture; store round trip across paths (entry JSON names neither checkout; first checkout deleted; own paths restored; changed declared-file byte, changed `build.rs`, changed env value are misses); checkout beside the lanes; real two-path Cargo build: `miss, local-hit, miss (data.txt edit), miss (env change)` and the second checkout's `gen.rs` names only itself. Passes with stable 1.94.0 and nightly-2026-07-20 (layout agnostic).
- RED: the same file against the S1 store and live buildscript module: 5 of 8 fail (vectors, binaries, round trip, beside-lanes, real Cargo).
- Updated for the one-form entries: `🌐️fleet-run` (2/2), `🧳️portable` run-wire test. Green: store contract, lanes, slot-held, S1 roots/frame-root/snapshot-roots (59 passing in the first batch).
- Stage `tsc` over the 7 touched files: only the overlay's missing `@types/node` / bun `import.meta.dir` noise, same as S1.

## Open (honest)
- Pre-existing, unrelated: `🧳️portable` "two machines compile one unit under the determinism contract" fails with and without this stage; `☁️offload` test cannot resolve a module in the overlay (stale `boot-LP1` path); the `scratch Cargo workspace` tests (`🧪️tests/🟦️.ts`, fleet main/uploader/rooted) refuse under the overlay's own `.cargo` (harness guard), so they did not run here; `🌍️cross-root` registry fleet-key case fails in the overlay (not touched).
- S1's stage was bare (no `stage.json`) until ~00:10 when it was restaged; mine is a full stage with bases from live. S2 repeats S1's 11 files byte for byte, so the three-way rebase after S1 is clean.
- Not run: Windows, a repo-wide Cargo build through the wrapper, `repo land check`.
