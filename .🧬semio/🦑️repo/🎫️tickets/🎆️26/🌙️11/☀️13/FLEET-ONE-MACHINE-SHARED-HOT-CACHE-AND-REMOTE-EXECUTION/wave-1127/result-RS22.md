ready to land: GI1e, TY1d, TY2c, TC1h, H445A0h (all restaged 12/04 ~20:50 on live after B160451; precheck prints OK for all five)

# RS22 (12/04): restage of GI1d, TY1c, TC1g, H445A0g

- GI1e (was GI1d): `door` dropped from the stage (live already has `land` on `image` and the `stage` loader). `gates` and `baseline` hand-merged on live: the stage's frozen-tree `tree` option kept next to live's `host`/`loadTimeouts`; the precheck had skipped these two as chain bases, but the base was the landed U3f tree, so they were real conflicts. `flow` re-merged on live (new base = live).
- TY1d (was TY1c): `typecheck/tests` merged on live (live removed the GENERATED INPUTS test, added STALENESS, wrote `as never` at the row.expected line; live side taken at the single hunk).
- TC1h (was TC1g): same tests file, same resolution (identical hunks as TY1d, so either lands first and the other merges clean). Verified by simulating the queue order GI1e, TY1d, TY2c, TC1h, H445A0h on a virtual live.
- TY2c (was TY2b, chain on TY1d): base of `typecheck/tests` moved to the new TY1d tree bytes and the tree re-merged; `flow` chained on GI1e (base = GI1e flow tree, the two edits are adjacent lines, hand-merged); `after` is now TY1d,GI1e.
- H445A0h (was H445A0g): `lock-queue` json dropped (live already words it "Queued ... " with the holder command); `progress/schema` re-done on live bytes (stage had reformatted the whole file, only the `machine` property added); `gates` import moved so it no longer touches GI1e's import hunk; `host d.mts` chained on TC1h (both append at the same end line; `after` is now H481d,H444d,TC1h); `promotion` import and `texts` json merged on live (live's new watch.native entries kept, the bazel prose waits stay removed). Zero-prose-wait law: two new live prose waits fixed in the stage (stage-run `overlay.busy`, tool-setup hook-bound schema `queue` and `queued`, plus the hook-bound test). No chain dependent (H445A1c, H445Bc, A1c, L5b, ...) bases on any changed H445A0 tree file.
- Queue: ids bumped in place, every `after` naming an old id rewritten (TY2c, LR1, A2e, H445A1c, H445Bc, L5b, A1c, J1b, N2d, L9d, W3e). No in-flight stage touched (B193013 held L11/c, V1, RG1, TR, S1, L14).

## Proof (one overlay of the union, nice 15, BUN_RUNTIME_TRANSPILER_CACHE_PATH=0, pinned py3.14 via SEMIO_TEST_PYTHON_BINARY; deleted)
- Stale-base files 3-way merged like the land does. Typecheck of 178 staged scripts: 4 errors, all `attest/tests` lines 1022-1039, identical on plain live bytes (live red, not the stages). Promotion and hook-bound test re-checked after the late merges: passed.
- Tests: typecheck (11 files) 81 pass, 2 fail, both live and load, not the stages (declaration-drift law: `slice-pool/reap` arity, a file no stage touches; generator-settlement timed out at 5 s under load, passes alone in 2.8 s). Land, baseline, typecheck baseline, image, lock-queue, wait, typed-wait, queue-progress: 143 pass. Prose-waits law: 2 pass after the fixes. hook-bound 15 pass, sealed processes 3 pass.

## Not mine, seen
- LR1: `conflict:graph` (cargo nx graph test) on live now; its base moved on live after my restage started, LR1 needs its own restage.
- H469c and H448a7 `gates` bases are the landed U3f tree (7ebe4e98/ec1adc57), a stale base the precheck skips as chain; they will refuse unless restaged.
