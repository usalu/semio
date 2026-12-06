ready to land: three chained stages MM2a (13 files), MM2b (10), MM2c (5) under /Users/ueli/semio-wave-sp/1204/MM2/{a,b,c}/stage; precheck prints OK for all three (11 other non-OK lines are pre-existing stages, unchanged by the queue append).

Queue: MM2a after A2e,H447d; MM2b after MM2a,A2e,H447d,J2c,SA1d; MM2c after MM2b,MM2a,A2e,H447d,J2c.

## What changed
- MM2a: canonical invocation identity v2 (profile, LTO/cgu/opt-level via flags, crate type, features, emit kinds, embed-bitcode, sha256[:16] toolchain digest) in the admission schema, used by broker, Rust scheduler and unit-cache key. Forecast tiers: own invocation rows, identity peaks (size-matched), neutral rows, foreign rows (x1.25), cold. Lean finals (LTO off) follow their flag.
- MM2b: durable ledger at .cache/f/invocation-ledger (plain directory, outside the .cache/b images): sharded, atomic (tmp+fsync+rename+dir fsync), provenance and body-digest validated, bounded per identity and per shard, absent or invalid reads as cold. Bounds persist across retries/restarts until a newer completed measurement replaces them; they apply after prediction and bypass the cold serial fallback and parent cap.
- MM2c: history refresh only at pass boundaries (min 30 s, 5 s timeout, 64 MiB cap), immutable swap of the history snapshot; running units keep their forecast.

## Before / after
- Same crate, old vs new flags: before one shared forecast; after distinct (own vs foreign x12500 basis points). Example: a 5.5 GiB measurement for old flags yields 6.9 GiB for the foreign invocation instead of being used as-is.
- Lean final (LTO off): before forecast at nominal componentFinalBytes; after componentLeanFinalBytes, replaced by its completed peak.
- Bound after prediction failure/restart/image recreation (rm -rf .cache/b): before lost with the image; after kept.

## Tests (overlay, all pass)
invocation 8 (corpus vs independent Python oracle), broker 8, available/broker 22, ledger 6 (Python reader + bun:sqlite query agree), refresh 4 (SQL window oracle), unit-cache key 11, Rust scheduler 22.
Typecheck of touched files: no errors in my files; remaining errors are in parent test (wardenTrigger), windows test, observation test and component-pass (predecessor job-slots mismatch in my overlay).

## Not mine (identical with A2e alone)
watchdog 2, available law corpus 2, deadlines 1, parent 1, replay 1 (fleet endpoint env), artifact "managed finals" 1.

## Notes
- Warden cancellations are covered through broker pid attribution; no command parsing for identity.
- units.jsonl stays image-local history; the ledger carries the identity bounds and peaks.
