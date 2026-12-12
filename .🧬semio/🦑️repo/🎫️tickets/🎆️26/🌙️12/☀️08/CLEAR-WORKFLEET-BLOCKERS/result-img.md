# Lane IMG: ready wiring check, disk-scaled image budget (12/11)

## Done
1. Typecheck of the ready sidecar path (`repo typecheck --local`, 147 files) found and I fixed:
   - `🚦️ready/🟦️.ts` `diskShort` (WDK wiring) used an undefined `volume`; now `machinePathV1(context.root,".cache")`.
   - `🛟️shed/🧪️tests/🟦️.ts` typed the oracle rows as `Record<string,boolean>`; now `Record<ReadyPeriodicTaskV1,boolean>`.
   - `💓️beat/🧪️tests/🟦️.ts` line 135 `row.action` cast like its neighbour.
   - `🖼️cache-images/🟦️.ts` `cacheImageReserveBytesV1` took `number` but callers pass `number|null` (cache gc, pre-existing errors); now accepts `null`.
   - Left alone (not ready, other lane): `resident/🧪️tests/🌐️host` uses `relieveGraphImage` that `HostServiceOptionsV1` lacks.
2. Disk-scaled image budget (schema first, TS and Rust twins):
   - Schema `volume.swapReserve` (2x RAM, max 64 GiB) in the shard protocol and its Rust copy `shards.json`: a swapping host writes swap to the same volume (m16 grew 38 GB on 16 GB RAM).
   - `nativeImageSwapReserveBytesV1`, `nativeImageBudgetBytesV1(volume, ram?)` (share less swap, min 24 GiB), `nativeImageBudgetNowBytesV1` (also lowered to allocated + free - host floor - swap reserve, so a nearly full volume shrinks the budget and names images before it fills); Rust `swap_reserve_bytes`, `image_budget_bytes`, `image_budget_now_bytes`. Re-exported in the packages entry.
   - `repositoryImageBudgetV1` (budget module) uses the now-budget with live free bytes and `os.totalmem()`.
   - `cache gc` (`🧹️cache-gc/⌨️command`): the over-budget retire set applies while free bytes are below max(reserve, floor) + swap reserve (the soft level, no longer only below the bare reserve); an over-budget image in a foreground run gets the rotation drain bound (not a single non-waiting try), so it retires proactively instead of waiting for a quiet moment. Idle/background runs still try once.
   - m16 example (245 GiB, 16 GiB RAM, images 100 GiB, 0.5 GiB free): budget now 45.7 GiB, so the largest images (rust first) are retired whole until it fits.

## Verified by
- `repo typecheck --local` on the ready sidecar path: before 7 errors; the 4 ready ones fixed; after edits typecheck of cache-gc command + cache-images (+16 importers) passes, earlier 7-file run had only the 2 null errors since fixed.
- `repo test-file`: ready shed 4, beat 12, image-guard 16 pass; shard volume test 4 (new swap test vs Python oracle + fixture), shard suite 32, budget volume test 5 pass.
- `repo cargo test -p semio-framework-repo-cargo-image-shards --lib swap_reserve` passes (reads the same oracle fixture `🧩️shard/🧪️tests/📏️volume/🔣️.json` key `swap`).

## Not done
- Whole ready suite (`🚦️ready/🧪️tests/*`) and fleet-collect cache-images tests not rerun after the `|null` change (type-only widening).
- Not exercised on a real worker; needs an install. The volume fixture JSON was reformatted when the `swap` key was added.
- `cache gc` wiring (reserve+swap threshold, drain) has no dedicated unit test; the pure functions are tested.
