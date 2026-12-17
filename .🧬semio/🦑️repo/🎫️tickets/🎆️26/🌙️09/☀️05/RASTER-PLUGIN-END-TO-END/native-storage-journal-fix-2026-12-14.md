# Native Storage Journal Fix 2026-12-14

## Root cause

1. `namespace-created` is an obsolete event: no current schema branch (`💾️storage/🧬️schema/🔣️.json`, `Event`) or projection names it. The shared journal `.cache/b/n/m/storage-events.jsonl` holds 56 of them from the pre-sibling generation (Dec 8). The retirement path in `💾️storage/🩹️stale` already models exactly this generation (its fixture `pre-sibling-namespaces` carries the same event), so the schema is right and nothing is forgotten.
2. Self-healing existed only for readers that go through `readHealedCleanupJournalV1` (the exclusive `transaction` and the `read` retry). `observeNativeStorageMaintenanceJournalPresenceV1`, used by the nx graph format store while "Planning build tool storage", called the bare `readCleanupJournal` under its exclusive journal lease, so the stale refusal surfaced as a hard failure and nothing retired the generation.

## Fix

`observeNativeStorageMaintenanceJournalPresenceV1` now reads through `readHealedCleanupJournalV1`: under the same exclusive lease it retires the stale generation (namespaces, images, journal) and reports the journal `absent`. Other refusals stay refusals.

Not changed on purpose: `observeNativeStorageJournalV1` and `observeNativeStorageMaintenanceJournalV1` (they must refuse an absent journal, so healing would only destroy state without a usable result), and the shared-lease readers (cannot retire under a shared lease).

## Test

New test in `💾️storage/🩹️stale/🧪️tests/🟦️.ts` reusing the `pre-sibling-namespaces` fixture in `🔣️.json`: the presence observation returns `absent` and only `manifests` remains in the root.

## Outcomes

- `repo test-file` on `🩹️stale/🧪️tests/🟦️.ts`: passed, 6 pass, 0 fail (after a 402 s capacity wait). Log: `🗑️generated/stale-test.log`.
- `@semio-tech/raster-js:test`, `:test-renderer-contract`, `:canonical-architecture`: started sequentially in the background (logs `🗑️generated/ts-test-3.log`, `ts-contract-3.log`, `ts-canon-3.log`, each ends with `EXIT=`). At the time of writing the first is still waiting for the previous graph service generation (pid 96291) to finish its slice read, so no execution result exists yet. Not yet confirmed that the journal self-heals end to end.

## Second pass (dev-raster-react-prototype failure)

The first fix covered only one exclusive reader. The failing run reads through a borrowed operation: the shared-lease `read` retried by catching the stale refusal after it was thrown inside a nested borrowed operation. The borrower (`📥️borrower`) records every rejected nested operation in `frame.failures` and `scope.failures` and rethrows them when the frame exits ("Native borrowed operation and accepted descendants failed"), so a catch-and-retry can never recover; the failure must never be produced at all.

Changes:
- New `ensureCurrentNativeStorageGenerationV1` in `🩹️stale/🟦️.ts`: an unlocked probe (cached per journal by inode, size and mtime), and only for a recognised stale journal an exclusive-lease retirement. It runs before a reader takes its shared lease, so no nested operation ever fails.
- Called before the shared lease in the native storage `read` (the catch-and-retry is removed), in `withNativeStorageReadCustodyV1`, and in `observeExistingNativeStorageStateV1` (`👁️existing`).
- `observeNativeStorageJournalV1` and `observeNativeStorageMaintenanceJournalV1` (exclusive readers) now read through `readHealedCleanupJournalV1`; with the presence observation all exclusive readers heal.
- Not covered: the mapping readers `isNativeStoragePersistentDescendantV1` and `readNativeStorageMountedChildV1` and the cleanup writers, which run inside an already held mapping or writer scope and cannot take the exclusive lease.

Tests (`🩹️stale/🧪️tests/🟦️.ts`, 8 pass): guard retires once and leaves current, incomplete and absent journals alone; a read custody under borrower-style failure accounting records no stale refusal. Rebudget, regrow and existing tests still pass (6 pass).

## Third pass (charge receipt of the retired generation)

After the guard retired the journal, the dev launch failed with "Original Native owner allocation disagrees with quote": the cache charge receipt `.cache/b/n/m/nx.json` still named allocation `e0683c94...` of the retired generation, and `nativeStorageOwnerAllocationV1` refuses a receipt whose expected allocation is not held. Fix: the stale plan now also records every allocation id the stale journal reserved, and `retireStaleNativeStorageV1` removes the root-level `*.json` charge receipts that name one of them (test extended in `🩹️stale/🧪️tests/🟦️.ts`, receipts of other allocations stay). The orphan `nx.json` left by the earlier incomplete retirement was removed once by hand (its journal was already retired and the receipt is derived from it).

## Dev launch status

Runs 3 and 4 of `dev-raster-react-prototype` get past the storage step (fresh journal and charge receipt are recreated, no unreadable or quote error) and then fail with `ENOSPC` writing `.cache/b/r/m/nx/artifacts/terminalOutputs/*`. The `.cache/b/r/m` image (31 GiB `fixed.dmg`) fluctuated between 10 GiB and 3.3 GiB free while concurrent cargo and Nx work ran; this is a build-image capacity question, unrelated to the journal. Logs: `🗑️generated/dev-raster-react-run-3-enospc.txt` and `dev-raster-react-2026-12-14.txt`.
