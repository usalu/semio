# 🩹️ Repairing the products partition `.cache/b/p` (27 December)

Nothing live was changed. After the trials `.cache/b/p` still holds the 0-byte `fixed.dir` of 26 Dec and no `image.json`.

## Short result

- The repair works on a scratch copy: write the anchor again, then the receipt. The maintenance then runs through, `m` is never moved, detached or emptied, and the run ends without an error.
- **The receipt raises the stakes.** With a receipt present, a *missing* anchor makes the product **delete** the whole partition. Without a receipt it only moves it aside.
- A cache server holding a lease would, with today's code, turn every `gc` into exit 1.

## Answers

### 1. What to write

| File | Content | Why |
|---|---|---|
| `fixed.dir` | `filesystemBytes` 25768755200, `maximumPhysicalBytes` 25769803776 (the declared values), `underlying` = identity of `v` read at that moment, `caseFold` "insensitive" | Equals the old 197 bytes except the device number |
| `image.json` | `version` 1, `mountDirectory` = the same identity as `underlying`, `platform`, `dev`/`ino`/`size` of the **new** `fixed.dir`, the same two byte limits, final newline, mode 0600, at most 4096 bytes | Form of `publishFixedPersistentReceipt` (`🧱️fixed/🟦️.ts:339`), checked by `fixedPersistentState` (`:352`) |

- **Budget:** without a receipt the budget follows the free disk (8.1 to 8.4 GB). With a receipt it is pinned to the receipt's `maximumPhysicalBytes` (`pinnedCapacityV1`, `📐️elastic/🟦️.ts:184`). So the anchor need not match today's budget. It must match the receipt, and `filesystemBytes` = capacity minus 1 MiB.
- Today's budget also works, but pins the small size for good. Read it **once**: reading the two numbers separately gave a mismatch and a refusal.
- The old device number (16777233) also works.
- The `underlying` inode **must** be that of `v`. A wrong one makes the verdict "rebirth" and the whole partition is moved aside.

### 2. Why there is no receipt

`birthProductsPartitionV1` (`🧷️products-image/🟦️.ts:16`) only calls `allocate` and `activate`. Only the common opener (`openPreparedNativeFixedPlatformV1`) publishes a receipt. **Every partition born this way is unopenable**: a fresh birth gave the same refusal as the live one (state "attached", further entry `usage`). This is a product bug.

### 3. What the reclaim does with a valid partition

| Step | Effect on `m` |
|---|---|
| Live snapshot set unreadable | returns `unknown`, opens nothing |
| Open | shared lease; state "attached", so no activation |
| Exclusive maintenance | gives up the shared lease, takes the exclusive one without waiting; reads anchor and identities; **no swap, no detach** |
| Charge | adds `products.json` and `storage-events.jsonl` to `m` (the live `m` has neither) |
| Start and end | `store.verify()`: identity checks and measuring, read only |
| Body | deletes only old, dead `m/c/<64 hex>` directories. The live `m` has no `c` |

- A process without a lease, holding a file open and writing every 5 ms: no path problem, same file, same inode of `m`. A watcher with 100,000 to 1.8 million polls per run never saw `m` or the index change or vanish.
- `detach` is only reached when a preparation fails, and a mounted partition with both files starts none (read).

### 4. Only one of the two files

| State | Result (tried) | Content |
|---|---|---|
| Neither (today) | refused `cache-partition-without-a-receipt-is-in-use-and-stays` | stays |
| Anchor only | same refusal, state "attached" | stays |
| Receipt only (anchor empty) | refused `Exact persistent fixed backing required` | stays |
| Both | runs, result `none`, or retires a dead cut | stays |
| Both, 64 MiB in `m` / old device number | runs | stays |
| Anchor with a wrong inode | rebirth | **moved** to `.cache/b/birth-…` |
| Anchor file absent, no receipt | rebirth as a disk image | **moved** to `p-stranded-…` |
| Anchor file absent, receipt present | "torn … dropped and is born anew" | **deleted** (`retireNativeTornReceiverV1`, `🧹️cleanup/🎛️command/🩹️torn/🟦️.ts`) |

### 5. Does the running server notice?

No (read). It checks only that `fixed.dir` is a file (`🧷️products-image/🟦️.ts:29`; `cacheAreaHomeV1`, `🧾️ledger/🟦️.ts:182`), and does not use the receipt. The index directory stays the same. `lsof` showed no file of either live cache process open below `.cache/b/p` at that moment. No restart is needed.

### 6. A lease for the server

- **Place:** `runCache`, `🛰️sidecar/🗄️cache/🟦️.ts`, directly after `ensureProductsImageAttachedV1` (line 54), released in the last `finally`.
- **Call:** `openRepositoryCachePartitionV1(context.root,"products",control,"existing")` (`📥️opening/♻️reset/🟦️.ts:60`), then `close()`.
- **Missing:** the sidecar context has no issued control. `RemoteExecutionSidecarContextV1` (`🧰️shared/🟦️.ts:8`, built at `sidecar/🟦️.ts:422`) would have to carry the invocation.
- **Tried with a held reader:** the reclaim answered `busy` and retired nothing, but the invocation was still **rejected**, so exit 1. With the reclaim wrapped in `withContainedIssuedResourceControlV1` the invocation resolved (result then reads `failed`, not `busy`).
- **Cost (read):** a permanent reader blocks every exclusive product maintenance. Queued ones wait up to 30 minutes and later readers queue behind them.
- **Not needed for the repair:** the reclaim never moves `m`.

### 7. Skip instead of repair?

- **For:** no live write; the state stays the one where the worst accident only moves content; exit 1 ends.
- **Against:** the partition stays unopenable for every other user of `products` (TypeScript builds, `🏗️build/🟦️typescript/🟦️.ts:16`; Bazel); dead cuts are never retired; every new birth has the same fault.
- **How:** test `repositoryPartitionBornV1(root,"products")` **before** entering the store. Catching the error afterwards does not help: the invocation is already failed (tried).
- **Recommendation:** skip now, repair later. Both are needed.

## Plan

| # | Step | Way back |
|---|---|---|
| 1 | Reclaim step: visible skip while there is no receipt; keep its failures inside `withContainedIssuedResourceControlV1` | take the code change back |
| 2 | Land `foreign-root-stage`; check no test or overlay can write `.cache/b/p` (overlays link `p/m` to the live one) | — |
| 3 | Birth publishes a receipt (birth through the common opener, with a test) | take the code change back |
| 4 | Copy `p/m` outside `.cache/b` (APFS clone, `cp -cR`) | delete the copy |
| 5 | Check, then stop if any differs: no `image.json`, no `fixed.dmg`, `v` empty with inode 1859144407, `m` on the same device as `p` | read only |
| 6 | Write `fixed.dir.new`, rename over `fixed.dir`. Never delete it first | none needed: anchor without receipt is safe |
| 7 | Write `image.json.new`, rename to `image.json` | **delete only `image.json`** |
| 8 | Read only: verdict `open`, state `attached`, `m` unchanged. Watch the next `gc` | as step 7 |
| 9 | Later, if wanted: server lease (needs step 1's containment) | take the code change back |

Use the product's functions for 6 and 7: `observeNativeDirectoryIdentityV1`, `nativeDirectoryAnchorBytesV1`, `observeNativeImageMountDirectoryV1` (see `writeAnchor`/`writeReceipt` in the trial script below).

**Rule after step 7: never remove, rename or replace `fixed.dir` or `v` while `image.json` exists.**

## What can still cost the index

1. Anything that removes `fixed.dir` after the repair: permanent deletion.
2. `v` replaced, or an anchor with a wrong inode: moved aside.
3. A test that reaches the live partition (the known hole, or the `p/m` link in overlays) writes into `m` directly; no lease or receipt stops that.
4. An explicit cache reset of `products`, or a Bazel storage reset: both act on a born partition (read, not tried).
5. The reclaim of the ledger area `fleet-cache-index` evicts old entries by age and size. That is its normal job and does not depend on the receipt (read). Its area budget grows with the pinned size.

## Tried, read, assumed

**Tried** (scratch, product functions): birth; damage; each repair variant; `reclaimDeadSourceCutProductsV1` with its real maintenance; a writer without lease; a reader with lease; containment.

**Read:** questions 2 (cause in code), 5, the cost of a lease, the `detach` paths, the ledger reclaim.

**Assumed or not done:** no real `repo cache gc`, no real cache server, no index of live size, macOS only. That exit 1 comes from the rejected invocation is inferred: the trial used a private invocation, not the command line. That steps 1 and 3 work as described is untested; no product code was written.

**Side effects of the trials:**
- The product created and attached small disk images below the scratch folder. All are detached and the trial directories removed.
- Early runs ran the product's once-per-process boot sweep for scratch lease directories (its records show `done: 0`). Later runs gave it an empty image list.
- Lease rows may have been added to the machine-wide registry `~/Library/Caches/semio/lease-registry` (not checked).

**Trial scripts and output:** `/private/tmp/claude-501/s/123895418084/scratchpad/partrepair-q7/` (`trial.ts`, `writer.ts`, `watch.ts`, `seed.ts`, `lib.ts`, `run.sh`, `*.out`). A reboot can clear it.

## Order since foreign-root is live (27 December, 16:15)

1. The three guards live and promoted: ask before moving, ask before deleting, skip a partition without a receipt in the reclaim. Before that no receipt is written: with a receipt a missing anchor means deletion today.
2. Copy of `p/m` outside `.cache/b` (APFS clone), then the anchor alone (steps 4 to 6 above). Tried: with an anchor and no receipt everything stays where it is.
3. The birth writes a receipt (own fix, own stage), so that no new partition is born without one.
4. The receipt for `.cache/b/p` (steps 7 and 8), then one reclaim is watched.

`.cache/b/r` on the hub is a different case: no anchor, no image, no receipt, but builds write below `m` since 25 December (the fallback of `repo cargo`). `imagelessMountSettledV1` moves such an `m` aside as soon as any TypeScript command asks for a path below it. `partition-move-guard-stage` stops that only while somebody works there or wrote within ten minutes.
