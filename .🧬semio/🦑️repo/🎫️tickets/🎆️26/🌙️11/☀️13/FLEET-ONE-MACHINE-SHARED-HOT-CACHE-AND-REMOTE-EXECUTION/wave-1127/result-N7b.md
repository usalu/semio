ready to land: /Users/ueli/semio-wave-sp/1203/N7b/stage (queued after L12,N7; stacks on L12's storage files, 29 existing files edited + 6 new; one hand merge with live's headroom-grow loop done)

# Result N7b: the optional graph cache inventory is a bounded, cancellable, progress-reporting background job, never part of a request

## Cause
- The whole-cache inventory ran on the request path: synchronous `inventoryV1` at ledger open (dirty or older than 24 h), at `intent()` (dirty), in `retire()` and in `recount()` after every eviction; an async `optionalInventoryV1` built an array of up to 1M entries for forced maintenance. A focused read whose fallback opens the graph writer paid all of it, plus the reservation growth that goes with the walk.

## Change
- New `inputs/storage/inventory` (schema-first: `OptionalInventory` in the storage schema, protocol + closed reasons cancelled/entry-limit/ancestry/leaf/depth/moved with en/de texts, grant `repository:graph-cache-inventory` shared 4 MiB / 64 handles):
  - `measureOptionalInventoryV1`: streaming async walk, constant memory (open directory chain, depth <= 64), 8 ms time slices that yield, progress callback, abort signal, typed refusals.
  - `createOptionalInventoryJobV1`: single flight per cache root; `peek` (last completed result), `status`, `request(epoch)` (non-blocking), `invalidate`, `cancel`, `onCompleted`, `settle` (the typed wait with progress, 3 attempts, closed refusal "moved").
- Ledger: no walk anywhere. A change counter (`pragma user_version`) is bumped by intent, clean, retire, markStale and a max change. `inventoryState()` returns epoch/dirty/usedBytes/stale; `settle({bytes,epoch})` applies a measurement only when the epoch is unchanged since the walk began (so a stale or concurrent walk can never under-count, and the generation/publication guarantees hold: a publisher still only publishes against a clean exact count or an over-estimate); `markStale()` makes out-of-band deletions visible across processes. Publish against a dirty ledger commits and declines the new reason `inventory-pending`.
- Storage writer open: no census. Dirty or unmeasured -> typed wait with progress (only when the body will publish); stale, post-eviction, post-maintenance -> proceed on the last count (a safe over-estimate) and request the job in the background; the job's completion settles the ledger and rebases the quota. Forced headroom retire uses the same streaming walker (`{bytes}`, no entry array).
- Farm `relieve` now also triggers on `inventory-pending` (unmeasured ledger: settle, retry once, stay unmeasured when refused).

## Which consumers truly need a fresh inventory (proved against the code)
- Needs it, gets the typed wait: a publisher against a dirty/unmeasured ledger (writer open when dirty, fixture open, farm relieve). Everyone else declines `inventory-pending` and requests the job.
- Does not need it, proceeds on the last count: stale remeasure (24 h), post-eviction, post-maintenance, retire, every reader. The count is only ever an over-estimate until settled, so quota can only be too strict, never too loose.
- Unchanged and out of scope: `headroom/🟦️.ts` has its own `inventoryV1` for the maintenance-only headroom retirement under exclusive custody (not a request path).

## Measurements
- Fake clock (deterministic, `inventory/tests`): 2 x 2000 entries at 0.2 ms per fs call: inline critical path > 1000 ms, with the job 5 ms.
- Real files, 60,000 leaves, machine load 82-95 (`🗑️generated/N7b/bench-60000*.txt`): the inline walk blocked the request and the event loop 22.8 s (64-entry yields run) / 50.4 s (time-sliced run); with the job the request path cost 0.95 ms / 7.96 ms, max event-loop stall 217 / 191 ms, same byte and entry counts. The background walk is slower in wall time (62 s / 116 s under that load, about 2.5x) which is the price of never stalling; nothing waits for it except a dirty-ledger publisher.

## Tests (TDD, fakes + oracle)
- Run and green in the overlay: inventory module 16 tests (13-row language-agnostic corpus + Python oracle, slicing/progress/abort/real fs/job semantics/critical path); `inventory-wiring` 6; admission (retired-drift oracle row, mock job settles to the census); retirement-window, headroom, primary, retirement, observation (quota); headroom-growth 6; shared-writer 4; lifetime; eviction-budget; rebase; farm relieve 9 (+ python oracle, 0 disagreements) and declined. 55+ tests in one batch, 0 failures. Real sqlite ledger probe (`N7b/work/ledger-probe.test.ts`, fake image, real file): dirty on open, moved/applied settle, clamp to max, markStale, publish after settle bumps epoch, retire leaves dirty and the next publish declines `inventory-pending`: 19 expects green.
- NOT run: the real-image darwin ledger/dataset tests (`📒️ledger`, `⏳️ledger-busy`, `♻️scoped`, `🪣️refusal`, `🩹️torn-closure`, `🔏️closure`, farm `🧽️retained`/`🧮️admission`/`🧯️cap`): the symlink-union overlay cannot give them a checkout root with real runtime entries ("Declared repository runtime entry required", "real authority ancestry"); none of those six non-ledger tests reference the changed code. Three `🎛️phase` tests (tooling use, membership) fail on a missing live binding `toolingUseScopesV1`, unrelated to this stage. The edited ledger test (settle/epoch/markStale rows, sqlite model) is staged but only the probe above exercised the module live; the train's own check will run it on a real image.

## Landing notes
- Stacks on L12 (relieve option, inputs facade) and edits the same storage mjs: the L12 hand-merged line (maintain loop) was merged again with live's new headroom-grow loop (`maintainedRetired` set after the maintain try/catch). If L12 lands changed first, `rebase.py` on this stage may need the same hand merge of the `maintain` line.
- No budgets raised; all paths <= 162 chars.
