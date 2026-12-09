# Rust image retirement starvation

## Root cause
Two places let peers keep admitting work while a pressure retirement waited:

1. `regrowElasticImageOutcomeV1` (cache-gc drain) took a queued, non-yielding exclusive turn on `native-fixed-image:<dir>`, then released it at once and called the reset. The reset then queued its own exclusive turn with `yielding:true` (`withExclusiveMaintenance({wait,yielding:true})`). A yielding writer never delays a later non-yielding reader (`queueTicketDefersV1`), so every new lane holder passed it and the retirement never saw zero holders. The drain only ever proved a quiescent moment that was gone before the retirement began.
2. `repo cache gc` skipped the rust image entirely whenever any compiler was live (`rustBusy`), even when the host was below its reserve, so no drain turn was queued at all.

## Fix
- `repositoryResetMaintenanceRequestV1(existingOnly,fair)` (reset/🟦️.ts): the retirement turn is fair (queue closed for later readers) when `fair`, yielding only for background maintenance. `resetInactiveRepositoryCacheNamespaceV1` / `resetRepositoryCacheNamespaceV1` take `fair`.
- `regrowElasticImageOutcomeV1` (maintenance/🟦️.ts): with a drain bound it no longer probes-and-releases; the retirement itself takes the fair turn, so running units finish, nothing new is admitted, and the image is retired the moment the last holder leaves. Units are never killed.
- cache-gc command: a live compiler no longer excludes rust when the drain is due (host below reserve).
- Test: `♻️reset/🧪️tests/⚖️fair` with a language-agnostic corpus (request shape and queue order).

## Note
`♻️reset/🧪️tests/⌛️wait/🟦️.ts` already fails independently: it parses `../../🟦️.ts` for functions that now live in `🧰️maintenance`.

## Further causes found while running the fix
3. The drain wait was cut at 15 s by the hold-and-wait rule: `repo cache gc` holds its exclusive `cache-gc-instance:` lease, which no class declared, so the queued image turn was refused after `holdAndWait.graceMilliseconds`; `dismantleRepositoryPartitionShardsIfQuiescentV1` swallowed the refusal as `busy`. Fix: class `cache-gc-instance` plus the declared edge to `image` in `🔒️leases/🧭️order/🔣️policy.json`; the dismantle now rethrows every error that is not a lease timeout. Test: `🧭️order/🧪️tests/🧹️gc-drain`.
4. The `partial` verdict was deterministic, not a holder: the rust image is sharded (cargo, components, sealed) and `dismantleNativeImageShardsV1` refused the whole pass while a live shard overlapped a carried path (`cargo/home/bin` ...), a path the retirement carries out and back in anyway. Fix: the dismantle carries the paths out first (`carryBeforeRetirementV1`, as every whole reset does) and the post-collection tool check repairs what is missing.

## Result
Shards dismantled by `repo cache gc`; host free rose from 19-21 GiB to 32 GiB. The home image `fixed.dmg` is still above the unmap cap (37 GiB allocated); with the host above its reserve it now retires at the next quiescent moment, no longer by drain.

## Finish
- `⌛️wait` repaired: it reads `🧰️maintenance/🟦️.ts` and its injected ports follow the current names (`callerOriginalRootV1`, `refuseCachingV1`); 2 pass.
- New `♻️reset/🧪️tests/🧳️dismantle`: the carry runs before `dismantleNativeImageShardsV1`, no `protectedPaths` are passed, only a lease timeout is `busy` and every other refusal is rethrown (source-structure test; behaviour of the shard pass itself stays covered by `🍎️image/🧩️shard/🧪️tests/🛡️carried`).
- Passing: `⚖️fair` (2), `🧳️dismantle` (2), `🧹️gc-drain` (2), `⌛️wait` (2), lease-order suite (81). Typecheck of the 6 touched files passes (24 errors elsewhere not counted).
- No re-promotion: no tooling source changed since the last successful promote (only tests).
