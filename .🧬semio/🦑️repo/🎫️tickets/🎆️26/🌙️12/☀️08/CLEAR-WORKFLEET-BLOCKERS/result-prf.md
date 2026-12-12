# Lane PRF result (12/11 evening): replica half-landed features finished, SWH verified

Paths below are relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica` unless noted.

## Done
- Re-check 18:56: all four pieces still absent. Reconstructed from call sites and finished (no peer claimed them):
  1. CPU profile on request (TS only): `🔬️profile/🟦️.ts` (`watchProfileRequestV1`, `profileOnceV1`, `parseProfileRequestV1`, `captureCpuProfileV1` via `node:inspector/promises`), schema-first `Profile`, `ProfileRequest`, `ProfileResult` in `🧬️schema/🔣️.json`, tests `🔬️profile/🧪️tests/🟦️.ts` (5 tests incl. a real inspector profile), README bullet. Request file `.cache/f/profile-request.json`, answer `.cache/f/profiles/<id>.cpuprofile` + `<id>.json`, en/de in the result message. The native engine has no in-process sampler: no Rust twin by design (documented in schema + README).
  2. `absorbQueuedLooseV1` (TS, `🪨️loose-drain/🟦️.ts`) and `Replica::absorb_queued_loose` (Rust, `⚙️engine/🌿️stage/🦀️.rs`): queued loose objects held by a witness pack and not on disk are absorbed and leave the queue within a budget.
  3. Fixture `🧪️tests/🧫️fixtures/⏳️inbound-slice.json` (it belongs in the shared TS fixture dir, the Rust test reads `../../🧪️tests/🧫️fixtures/`) plus a TS test in `🧪️tests/🟦️.ts` (`inboundSliceV1` against the same cases and the schema constants).
  4. Found a THIRD and FOURTH half-edit while loading: (a) checkpoint durability (`state.ckp.prev`): TS `💾️state/🟦️.ts` `syncDirectoryV1`, `writeCheckpointV1({keep})`, chunk-copy-before-hash (live columns), `📇️book/🟦️.ts` paths `checkpointPrevious/checkpointCorrupt/walPrevious`; Rust `write_checkpoint_kept` (state crate), `persist.rs` `StatePaths`, previous-slot load with `replay_previous`, keep/refresh/corrupt handling in `Snapshot`; README bullet. (b) `ReplicaBookV1.hasPrefix` (`📇️book/🟦️.ts`), used by the apply-class edit in root `🟦️.ts` and absent, which broke every apply (`replica.book.hasPrefix is not a function`, 90 test failures in the first suite run).
- SWH TS change was NOT in the tree any more (overwritten by a concurrent writer between 18:50 and 19:09): re-applied `queuedHoldsV1` (hold every queued untracked path except `.git/`, `.cache/f/`) and removed `queuedUntrackedOlderV1` + its call. Verified present at 20:25; if `queued-publish` fails with "does not publish" cases again, check this first.
- Oracle `⚙️engine/🧪️tests/🐍️.py` now models `refresh` and the blind-put hold (33/39 scenarios agree, was failing the SWH vector).
- Fixture `🧪️tests/🧫️fixtures/🧓️older-copy.json`: another lane rewrote it (19:25) while I added `published`; theirs stands.

## Verified-by (ran)
- Rust engine lib (`repo cargo ... test -p semio-framework-replica-engine`): 56 pass, 1 fail (`an_older_copy_on_disk_is_replaced...`: fixture case "an old file whose bytes the fleet never published is an edit": Rust follow `put()` has no published-before check; the TS twin `publishedBeforeV1` also is not yet used by `🛬️materialise`; this is the older-copy/SWD lane, not SWH). SWH vectors (lineage.json x4) and the new SWH Rust test pass; checkpoint recovery test passes.
- Rust daemon: 29/29. Rust state crate: 6/6.
- TS: `🔬️profile` 5/5; `💾️state` 11/12 (the 272k-entry load timing test, 1.9 s vs 0.9 s under load 55); `⚖️clash` 23/23 (run alone, 478 s; first suite pass 21/23 with a "stale" attestation verdict after 135 s of load); `🧪️tests/🚧️queued-publish.ts` 3/4 (SWH tests pass; "an untracked file with new content on a queued path is a concurrent edit and still publishes" fails because the apply replaces an old-mtime, never-published file as an "older copy": same missing published-before check as above).
- Whole replica TS suite via `cls/one.sh` (4-way): 107 real test files (3 of the 110 listed are sidecar helper files, exit 2, not tests). First pass 72 pass / 35 fail (most from the missing `hasPrefix`); after the fix the 35 re-run: 25 pass, 10 fail. Total 97/107 files pass; 1047 passing tests, 157 failing counted in the two passes (first pass includes the hasPrefix wave, so the fail count is an upper bound).
- Remaining 10 failing files and cause: `🐌️slow-fs` (40 ms-stat timing under load), `🏷️apply-class` (vector class mismatch, apply-class lane mid-edit), `🏁️race` (store guard), `💾️store` backlog slice (3000 applied vs bound 1024: apply-take constant of the apply-class lane), `🚧️queued-publish` (see above), `🛡️resilience` (apply time budget test), `🩹️heal` (yield timing, 24 s), `⚖️clash` (load flake, 23/23 alone), `🪨️loose-drain` (python oracle + vectors of the packgate/loose lane), `🧭️agree` (4 checkpoint-agreement tests under load/apply changes).

## Not done
- Not touched: the older-copy published-before check in Rust follow and TS materialise, apply-class vectors, loose-drain python vectors: other lanes were still editing (fixture 19:25, root `🟦️.ts` 20:16).
- No test of `absorbQueuedLooseV1` on its own in TS (covered end to end by `🪨️loose-drain.ts` apply path and in Rust by the engine test).
- No Rust twin of the profile request (by design).

INSTALL REQUEST (PRF+SWH): the TS replica daemon (restart) and the native replica engine/daemon, but only after the older-copy lane lands its published-before check (then `queued-publish` 4/4 and the engine lib 57/57); until then the SWH hold itself is verified (3 SWH vectors/tests green in Rust and TS).
