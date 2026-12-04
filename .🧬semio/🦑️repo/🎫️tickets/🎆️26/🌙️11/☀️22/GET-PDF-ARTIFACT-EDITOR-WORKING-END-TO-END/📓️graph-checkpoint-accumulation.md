# Graph owner checkpoints did not accumulate across retries

## Root cause
`openOwnerCheckpointV1` (`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/💾️owner-checkpoint/🟦️.ts`) kept every completed owner in memory (`pending`) and wrote a pack only when the next `save` found `flushMilliseconds` (15 s) elapsed, 32 records pending, or the byte cap hit; otherwise only on the final flush or an abort signal. A SIGKILLed worker (warden cancel, "ended from outside") runs neither, so every owner completed since the last flush was lost. With heavy owners taking minutes the tail is large (36 discovered, 14 restored; 23 then 16). Two further defects compounded it:
1. `flush` cleared `pending` before `publish`; a refused publish (quota) or a failed write dropped the batch for good.
2. Packs roll over 256 slots by sequence; the slot being overwritten silently dropped its still-live owners (each pack held only the batch it was written with).

## Fix
- `save` now writes the pack at once (every completed owner is durable on completion); the interval flush and `flushMilliseconds` are removed (schema Limits too).
- `flush` removes records from `pending` only after a successful publish; a refused or failed publish keeps them for the next save or the final flush. Pending is bounded (32 records, pack byte cap, oldest evicted) and one pack takes at most 32 records so its header stays valid.
- When a pack overwrites a rolled slot, live owners of that slot are read back (hash verified) and carried into the new pack, up to the record and byte caps.

## Files
- `.../💾️owner-checkpoint/🟦️.ts`
- `.../💾️owner-checkpoint/🧬️schema/🔣️.json` (removed `flushMilliseconds`)
- `.../💾️owner-checkpoint/🧪️tests/🔣️.json` (new language-agnostic `accumulation` case: 40 owners, completed per attempt `[6,6,6,6,6,6,4]`, first publish refused)
- `.../💾️owner-checkpoint/🧪️tests/🟦️.ts`: new tests "every completed owner is durable at once, so retries ... accumulate monotonically" and "a refused publish keeps the owner pending ..."; updated the kill test (second owner now survives), the roll test (rolled slot keeps its live owner), replaced the flush-interval test.

## Verification (bun directly, `bun test ./🟦️.ts -t <name>` in the tests folder)
Pass: interrupted discovery, foreign scopes, alternating writers, full journal, stale memo, large owner/quota refusal, aborted read flush, giant owner, kill test, accumulation, refused publish.
Not passing here: "the selected writer publishes a pack ..." fails with SIGTERM and `ENOENT lstat .cache/test-sandbox/<id>` (the sandbox directory vanished mid-test, environmental, other agents share the cache); not proven unrelated to a clean tree, but the path it exercises (save then `flush` no-op, one publication) is covered by the passing tests. A full-file run printed no summary in the shell (that test aborts the process), so tests were run by name.
Caveat: running workers pick this up on the next graph service generation. Per-save fsync cost grows with owner count; each save writes one small pack.
