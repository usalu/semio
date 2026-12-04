ready to land: /Users/ueli/semio-wave-sp/1203/C1/stage (C1c) and /Users/ueli/semio-wave-sp/1203/TC1b/stage (TC1d), both queued after LP1b

# FX1: C1c and TC1d restaged on live (12/04)

## C1c
- The TS2769 at unreached.test.ts(23,42) is fixed by typing the matcher, `expect<string|undefined>(...)`, no cast. The file is now in the stage with its live base.
- C1's store and staleness edits were dropped. Live moved after the refusal (store 03:58, retention 03:39, staleness 03:25 on 12/04): a peer rewrote both onto `RemoteCacheIndexV1` (digest table keeps blob sizes, `shed()` only shrinks index holes, judge has no per-extern arrays). That covers what C1 fixed, and the old patch cannot merge (6 and 1 conflicts against the base from the H419-policy overlay).
- The pass-working-set test is rewritten over the public store API (put, collect, shed, usage): the referenced bytes equal the independent Python oracle, and a shed between and during passes costs no further stat. It passes on live code.
- Proof (overlay boot-FX1, nice 10, transpiler cache off): 3 tests pass; stage-restricted typecheck: 2 files, 0 errors.
- Warning for C2: it is stacked on C1's store and staleness files as base, so it is stale against live regardless of this restage.

## TC1d
- 6 stale files re-merged 3-way (base found in earlier overlays by sha, ours = stage, theirs = live): 5 merged cleanly; birth/🟦️.ts conflicted and was resolved by taking live's body (new time-travel path) plus TC1's import and widened return type `Readonly<Record<string,unknown>> | NativeBuildCallerCapabilitiesV1`.
- Live bytes copied to stage/base/<sha256>, the 6 bases updated, id TC1d.
- Proof: typecheck of all 56 files (22 importers) passed; hub test (with SEMIO_TEST_ARTIFACT_DIR) 5 pass and slice-run-alone tests pass.

# C2b (added 12/04)
- C2 restaged as C2b, queued `C2b /Users/ueli/semio-wave-sp/1203/C2/stage C1c`. Slice 2 (packed sidecars: packed module, store, retention, collector, staleness, sharing test deleted, responsive test) is dropped: live's index rewrite already holds sidecar metas in typed arrays (`setMeta`), the same goal, and those files no longer merge.
- Slice 1 (governor never collects synchronously, backs off when a collection gains nothing) is NOT covered on live (level 2 still calls `Bun.gc(true)` every 4th sample), so it stays: memory/🟦️.ts merged cleanly, the schema merged cleanly, the Python model conflicted only in its docstring and was resolved by keeping both (index% from live, backoff text from C2). Live's new `indexBytes` bound is kept.
- Proof (overlay boot-FX1, nice 10, cache off): memory tests 11 pass 0 fail (incl. the 150-run Python equality test); stage typecheck 5 files, 0 errors. Overlay deleted.
- The `cache-rss-guard` stopgap must still be deleted after the heap is confirmed flat (note from C2).
