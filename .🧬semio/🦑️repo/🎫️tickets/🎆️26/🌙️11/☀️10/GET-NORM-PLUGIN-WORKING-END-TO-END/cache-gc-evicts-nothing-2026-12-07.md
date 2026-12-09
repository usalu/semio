# Cache GC evicts nothing (2026-12-07)

L = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`, G = `L/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc`.

## Causes

1. `repo cache gc`, `--reclaim` and the automatic reclaim run `collectRustImageV1` (`G/♻️auto-reclaim`). It had no lane stage: temporaries, sessions, runs, units, stale targets only. The 42 GiB in `u/l/<lane>` were never touched by it.
2. The only lane collector, `planGcV1` (background collector, exit-75 path `collectAfterOutOfSpaceV1`), had two gaps:
   - Its need is share based (`gcNeedBytesV1` on the image). It never saw the host volume under its critical mark (the images are sparse files on it).
   - A lane used within 12 h (declared flavour) counts as retained. A retained lane in its own image (`own`, all lane shards) was never a pressure victim. All 13 lanes were retained and own, so only `removeIncremental:["p39307"]` came out.
3. The oversize message "kept (journal): it retires at the next quiescent moment" was false for `journal` (and `linked`): the journal does not admit whole retirement, so waiting never retires it.

## Fix

- `G/🟦️.ts`: `hostReliefNeedBytesV1` (hard/critical host mark, shared with the watch), `laneReliefOrderV1` (idle = not live and not restart-held, oldest first, non-retained before retained, own retained only when allowed), `GcInputV1.hostNeedBytes`. Under host need the plan removes lanes oldest first, own retained ones included. `collectGarbageSingleFlightV1` reads the host free bytes (option `host`), plans with the live host need and retires the idle lane images after removing lanes, so the blocks return to the host before the launcher measures again.
- `G/🧵️lanes` (new, with bilingual schema): `collectIdleLanesV1` removes idle lanes through `removeIdleLaneV1` (own claim, custody evidence) oldest first until the need is covered, skips live, restart-held and compiler-active lanes, then retires the idle lane images. Dry run reports the plan.
- `G/♻️auto-reclaim`: `collectRustImageV1` runs the lane stage last, need = max(remaining image need, host need). Host need only drives this stage, so units are not evicted inside a sparse image for a host shortage they cannot relieve. Option `host` for tests.
- `L/🏗️build/🧹️cache-gc/🛌️idle` + `⌨️command`: `oversizeRetirementDeferralV1`; `journal` and `linked` now print "not retired by waiting, idle lanes, units and sessions are evicted instead" (en and de) instead of "retires at the next quiescent moment".

TS/Rust twins: the Rust lanes twin (`L/🏃️process/🦀️cargo/🛤️native/🛤️lanes`) covers the pool (acquire, trim), not the collector plan or `collectRustImageV1`; nothing to mirror there. Not promoted or installed: the native `repo` binary needs promotion before `repo cache gc` on the Mac gets the fix.

## Tests (all through `repo test-file`)

- New `G/🧪️tests/🧵️host-relief/{🟦️.ts,🔣️.json}`: host need vectors (5.5 GiB free: 16.5 GiB need) plus Python oracle, relief order, plan vectors plus Python oracle (six idle own retained lanes under host need: oldest four removed; no host need: kept; held and live kept), real on-disk lanes (oldest-first removal until need met, held/live/restart/compiler-active kept, dry run removes nothing), `collectRustImageV1` (nine 3 GiB lanes at 5.5 GiB host free: six oldest unheld go; above the hard mark none), `collectGarbageSingleFlightV1` (recent lanes go under host need, stay above it), deferral vectors. 9 pass.
- Neighbours pass: `G/🧪️tests`, compilers, auto-reclaim, headroom, temporaries, units, product-retention, restart-hold, `🛌️idle` tests.
- `L/🏗️build/🧹️cache-gc/🧪️tests/🟦️.ts`: 30 pass, 1 fail "a delegated reclaim refusal is structured..." (a delegate throwing ENOSPC propagates out of `collectCacheV1` in the runner). Runner and that test are staged by another agent's in-flight edit; the stack does not enter code of this change.
- `G/../🧪️tests/🟦️.ts` (unit-cache root) was skipped by the harness before and after.
- No Rust tests were needed or run.
