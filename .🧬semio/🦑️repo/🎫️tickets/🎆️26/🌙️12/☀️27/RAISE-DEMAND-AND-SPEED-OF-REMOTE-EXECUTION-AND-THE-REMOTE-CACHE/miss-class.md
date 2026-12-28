# Count the classes of action-result misses

Stage: `~/.local/share/semio/miss-class-stage`. `after`: `cache-auth-stage`. Not landed.

## Change
- `GET /status` now has `miss-new`, `miss-evicted`, `miss-stale` in the `ac` row, in `session` (this run) and in `counters` (persisted ledger plus this run).
- The names come from `REMOTE_CACHE_MISS_REASONS_V1`, next to `classifyRemoteCacheMissV1`. The `404` header and the counter use the same value.
- `stale`, answers, eviction and authentication are unchanged.
- Both `Counter` schemas allow `^miss-[a-z]+$` (closed status schema and fleet view schema).

## Read with care
- A ledger from before this change has misses without a class, so the three classes sum to less than `misses` in `counters`. In `session` they add up.
- `evicted` needs the server to still remember the dropped key. Without the retention ledger that memory is lost at a restart (existing behaviour), so such a miss counts as `new`.

## Files (below `tree/`, C = `…/📚️library/🏗️build/🌐️remote-cache`)
- `C/🖥️server/🟦️.ts` (based on the `cache-auth-stage` version)
- `C/🖥️server/🧬️schema/🔣️.json`
- `🏗️build/🏃️execution/🧬️schema/🌐️remote-cache.json`
- new: `C/🖥️server/🧪️tests/🧮️miss-class/{🟦️.ts,🐍️.py,🔣️.json}`

Other status readers: the fleet status reader only sums `hits`, `misses`, `puts`; `cacheStatusMetricsSourcesV1` reads store usage only. No change needed.

## Test state: nothing has passed or failed yet
- One run was started: the new test on the stage (`repo stage test`). It gave no result after about 45 minutes on the overloaded hub and was stopped with SIGTERM. No exit code.
- Not shown: red before the change, green after.
- Not run: typecheck, and the existing tests below.

## To run (one command, from the checkout root)
```sh
C='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache'; T="$C/🖥️server/🧪️tests"; SEMIO_LANGUAGE=en nice repo stage test ~/.local/share/semio/miss-class-stage -- "$T/🧮️miss-class/🟦️.ts" "$T/📈️counters/🟦️.ts" "$T/📊️status-contract.test.ts" "$T/🪦️miss-reason/🟦️.ts" "$T/🟦️.ts"; echo EXIT $?
```

For the red proof: put the files from `base/` (names are the hashes in `stage.json`) over the three changed files in `tree/`, run only `🧮️miss-class/🟦️.ts` (it must fail on the missing `miss-*` counts), then restore the staged versions.
If an existing test is red, check it without the stage too.
