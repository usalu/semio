# Native owner allocation disagrees with quote

## Raised where, compared what
`nativeStorageOwnerAllocationV1` (`native-build/💾️storage/🎟️owner/🟦️.ts`), called by `acquireNativeStorageOwnerV1` from `repositoryCacheStoreReservationV1` (cache stores) and `repositoryCompilerReservationV1`. The quote is the on-disk charge receipt (`<partition>/m/<label>.json`, e.g. `nx.json`) naming `allocation`; the allocation is the row of the same owner in the partition journal `storage-events.jsonl`. It refused when the journal row id differs from the quoted id, including when the journal has no row at all.

## State found (read-only)
`.cache/b/n/m/nx.json` quotes allocation `eca13394...` for `repository:nx-store`, but `.cache/b/n/m/storage-events.jsonl` no longer exists (manually retired generation). Every other partition has receipt and journal in agreement (t, d, g, o, p, r). `nx:storage-planning` opens the nx store, hence the failure.

## Root cause (a)
Retiring a stale journal generation left its quote: the receipt lives in the caching layer, the journal in the Native layer, and nothing invalidated the receipt. The quote of a retired generation then looked like a foreign allocation (a defect) forever, so the command was bricked.

## Fix
- Owner: a quote whose owner holds no allocation is its own stale refusal `storage.original-native-owner-allocation-is-retired` (code `stale`, en/de); a different or changed allocation stays `disagrees`. Predicate `isRetiredNativeStorageOwnerAllocationErrorV1` (follows the cause chain). Rust mirror updated.
- `repositoryCacheStoreReservationV1` and `repositoryCompilerReservationV1`: on that refusal, under the exclusive charge lease and only if the receipt still names the quoted allocation, retire the receipt, then acquire again without quote (fresh reservation, new receipt). No Native call happens with the receipt lease held (charge-order law kept). `existingOnly` readers still refuse.
- State needs no manual repair: the next open re-quotes nx.

## Tests
- `owner/🧪️tests/🟦️.ts` + `🔣️.json` (6 JSON cases, error code and cause chain): pass bun-direct.
- Charge-order law of the store (`reservation/🧪️tests`, new JSON case `retired-generation`, schema field `retired`): passes under `repo test-file`. Also fixed its stale `/owner allocation/` regex (refusals are machine keys now).
- Compiler charge-order law with new case `retired generation re-quotes`: passes bun-direct.

## Follow-up: the first fix could not work (run 20261214T030259054Z-66214-rmmiy4)
### Root cause (b)
`nx:storage-planning` still failed with the retired refusal. The re-quote catch of the first fix never got to run: the refusal was raised inside `port.withOperation(...)` (`acquireNativeStorageOwnerV1`), and `track()` in `routing/📥️invocation/🏃️process/🟦️.ts` treats every unhandled rejection of an admitted operation as the failure of its owner: it sets `accepting=false` and records `failures[0]`. So catching the error afterwards found the whole process admission closed ("Original process admission closed - first failure: stale native-build.storage.original-native-owner-allocation-is-retired"), and the retry (`acquire()` again) was refused as the consequence. Only `ResourceLoanDeadlineExhaustedV1` and `CallerAnswerV1` are exempt.

### All paths that can raise it
Only `acquireNativeStorageOwnerBodyV1` raises it, and only when a caller passes `expectedAllocation`. The only two callers that do are the cache Store reservation (all partitions: acquire, `recheck` path of every writer open, reset) and the compiler reservation. `existingOnly` readers use `recoverNativeStorageReservationV1` by id and never raise it; they keep refusing. Read custody, `requireNativeStorageReservationV1` and `recheck()` do not consult quotes. All 12 receipts in `.cache/b/*/m/*.json` follow the same two code paths; only nx had a retired journal.

### Fix
- New `nativeStorageOwnerRetiredV1` (`native-build/💾️storage/🟦️.ts`): under Native read custody it answers whether the journal holds no row of the owner; it never refuses, so no admission closes.
- `repositoryCacheStoreReservationV1` and `repositoryCompilerReservationV1` ask it before acquiring when a receipt exists (writers only); if retired they take the exclusive charge lease, drop the receipt only if it still names the quoted allocation, then acquire without quote (fresh allocation, fresh receipt). No Native call with the lease held. `existingOnly` unchanged.
- The refusal `storage.original-native-owner-allocation-is-retired` stays in `nativeStorageOwnerAllocationV1` (race: journal retired between probe and acquire, and any reader) but the unused predicate `isRetiredNativeStorageOwnerAllocationErrorV1` was removed.

### Tests (JSON-driven)
- `owner/🧪️tests/🔣️probe.json` (4 cases, cross-checked with SQLite `json_each`) + new test in `owner/🧪️tests/🟦️.ts`: bun-direct pass (2 tests).
- Store charge-order law `retired-generation` now expects probe, retire, acquire, write (`repo test-file`: pass, 2 tests).
- Compiler charge-order case `retired generation re-quotes`: its acquire mock now fails if a retired quote is passed to Native; bun-direct pass.

### Promotion and typecheck
Promoted as sealed snapshot `2a271c9a7a74` via `SEMIO_REPO_SEAL=promote repo test-file -- <owner test>` (passed). `repo typecheck --local --no-importers` on the four changed sources was memory-gated and still compiling the `library` project when this note was written (run 20261214T034055455Z-86216-stvfk6); no diagnostics yet.
