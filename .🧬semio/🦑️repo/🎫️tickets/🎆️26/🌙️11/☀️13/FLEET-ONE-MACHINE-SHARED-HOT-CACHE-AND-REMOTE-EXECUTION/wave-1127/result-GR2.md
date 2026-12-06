ready to land: /Users/ueli/semio-wave-sp/1204/GR2/s1 (GR2s1, 8 files, no `after`: touches no GR1s1 or SI1c file; bases = live; queued last, precheck prints `GR2s1 OK`)

# GR2 (wave 13): who deleted 17 sealed closure leaves, and how it can never happen again

## 1. Audit: every code path that unlinks under `build-input-closures` / `build-lock-closures`
| path | consults sealed generations? | verdict |
|---|---|---|
| `retireBuildGraphClosureProofV1` (`📏️headroom/🧾️closures/🟦️.ts`, the disk-pressure relief, run by the image maintenance callback) | references = every record/fragment row in the image, but **no age floor and no seal rule**: any leaf no fragment names yet is a candidate, largest first | **faulty**: a leaf staged by a generation that is still being built has no fragment, so pressure relief removes it |
| `supersedeBuildGraphClosuresV1` (`🗂️members/🔎️scan/🟦️.ts`, `cache gc` closures step / reclaim) | counts every fragment in `generations/o` (a superset of all readable generations) under leases of canonical + every selection/context, **but takes no lease on `generations` (the seal writer), and its only protection for an unnamed leaf is a 1 h mtime grace** | **faulty** for builds longer than the grace: leaves are written when a project is inferred, fragments only at the seal, hours later |
| CAS collector (`🗄️cas/🧹️collector`, `cache cas gc`, `🆘️full-disk`, `🪦️reclaim`) | area `graph-closures` is `protectedEntry` always ("the graph owns retirement") | cannot delete |
| `📥️inputs/🟨️.mjs` leaf publication (`rmSync(temporary)`), remote-exchange `rmSync` (temp files, memo files) | n/a | delete only their own temporaries/memos |
| disk-guard collectors `land-overlays`, `stale-waves`, compile caches, read-verdicts | n/a | operate on `~/.l`, waves, caches; never the closure store |
| GR1 closure repair (`settleClosure` purge) | n/a | purges records, never leaves |
Image reclaim / dmg detach does not unlink leaves.

## 2. Evidence (read-only, live `.cache/b/g/m`)
- Census (Python over `generations.closures.json` and both leaf directories): 16,116 leaves named, 17 absent (all `build-input-closures`), named by 20 fragments.
- **All 20 naming fragments were written `12/03 12:19`, one batch, two minutes before the only manifest (`dba8ba15…`, 12:21): generation 0 is the first seal this image ever had.** Until 12:19 every leaf of that build was unreferenced by any fragment; the build ran for hours. That is exactly the window in which both collectors above (headroom: no grace at all; supersede: 1 h grace, no seal lease) may take leaves, and the fragment writer does not verify that the leaves it names exist, so a sealed generation then names them anyway.
- The cache keeps no deletion log (`storage-events.jsonl`: 2 reservation rows; `boot-recovery` journals: image detach only), so which of the two fired is not provable. Not guessed further; both are fixed.

## 3. Fix (GR2s1; schema first, en/de)
New module `🧾️closures/🔒️seal-retention` (`🧬️schema/🔣️.json`, `🟨️.mjs`, `🟨️.d.mts`):
- `sealedGenerationsV1(root)`: every manifest in `generations/m` (not only the current pointer): seal time, owner fragments, and whether each fragment is still on disk.
- `closureRetentionV1`: a leaf is releasable only if no fragment names it **and** a sealed generation exists **and** every readable generation is complete **and** the leaf is not newer than the newest seal. Reasons `referenced | unsealed | no-sealed-generation | unproven-generation`. A store without a `generations` directory keeps the plain reference law.
- Wired into both collectors: headroom filters the planner's candidates (so the budget is not spent on kept leaves); supersede filters at collection **and again under all leases inside each batch**; the closure implementation pin list now includes the module and its schema. `ClosureSupersedeReportV1.retained` reports what was kept.
- Deletion journal: `<image root>.closure-deletions.jsonl` (`.cache/b/g/m.closure-deletions.jsonl`, beside the image, outside the volume the collectors empty). One row per removal, written and fsynced **before** the unlink: collector (`headroom|cache-gc-closures`), namespace, key, bytes, leaf mtime, newest seal, the readable generations checked (newest 16 listed + count), reference count. Bounded: compacted to the newest 8192 rows past 4 MiB. Readers: `readClosureDeletionJournalV1`; texts `closureDeletionTextV1`, `closureRetentionTextV1`, `closureDeletionEmptyTextV1` (en/de, schema-held).
- Changed existing tests (`🧹️supersede`): the two cases that modelled "generations directory without a sealed manifest" now say the build is kept, then seal one and expect the removal.

## 4. Proof (overlay `~/.l/3f08/boot-GR2` = `cp -cR` of boot-RS39 with the 8 stage files, nice 15, `BUN_RUNTIME_TRANSPILER_CACHE_PATH=0`, direct bun `--timeout 120000`, `SEMIO_TEST_PYTHON_BINARY` = pinned 3.14.5; no write outside the overlay; deleted)
- Green: new `🔒️seal-retention` test 8 pass; `🧹️supersede` 16 pass (24 across both files, 280 expects). The law tests compare against an independent Python oracle (`🐍️.py`, `os.walk` over the fixture store: refs from every fragment/record, manifests, fragment presence, seal time) on four stores (two readable generations with an older one naming a leaf; unsealed build; incomplete generation; legacy no-generations) and on 12 randomized stores.
- Red-before: the same new test file with the two collector files replaced by live bytes: 5 of 8 fail (law 1, 2, 3, journal, wiring); the retained leaf is removed.
- Stage-restricted `tsc` over the 4 TS files (closure proof, scan, new test, supersede test): 0 errors.
- Baseline equality: `members` tests (`🗂️members/🧪️tests`, `♻️lru`, `🔎️scan`) 17 pass / 6 fail with the stage and **the identical 6 fail with live bytes** (overlay has no git checkout / env gap), so no regression.
- Not run: `closures/🧪️tests/🟦️.ts` (headroom with a real private repository) fails to start in any overlay (`private-repository-parent-too-deep` / no checkout root); the headroom wiring is covered by a source-order test (retention before plan, journal before the unlink) and the shared pure function. Not run on the real 17-leaf store: after landing, GR1s1's repair re-derives them; the journal then attributes the next loss.

## 5. Follow-ups
- The journal append is required before an unlink: if the volume under `.cache/b/g` is completely full the relief stops rather than delete unattributed.
- Optionally print `closureRetentionTextV1` in the `cache gc` closures step (needs one line in the cache-gc texts file, not touched here).
- The fragment writer should verify that the leaves it names exist at seal time (would have refused a generation naming absent leaves).
