# `repo test-file`: "Tooling publication exceeded its memory reservation" (23 December)

## Cause
Every promotion ends with `collectSealedStoreV1`, and at most once a minute that runs `collectNamedContentsV1`: it reads every `<digest>.json` of every entry as one string and keeps the digests `matchAll` found in it. Those strings are slices, so each keeps its whole file alive. The process therefore holds all manifests of the store at once.

- Store today: 333 files, 1,915 MB. Grant of the publication: 1,024 or 2,048 MB.
- Measured, the function alone, from 45 MB: over 1,098 MB when my watchdog ended it.
- Learned peaks of this machine: completed publications 92 to 772 MB, stopped and segmented ones 2,600 to 3,800 MB. That is the "once a minute": a publication that collects holds gigabytes, one that does not holds a few hundred MB.
- The publication itself is not the problem: capture and publication of the preflight kernel reached 450 to 548 MB.
- The test files asked for play no part: the promotion of the tooling runs before the test.

`repo test-file` failures of the day in the run records: 219 with this message, all exit 1, none ran a test.

## Why the store is that large (second finding, not fixed here)
32 of the manifests, 1,744 MB, are snapshots of 8 to 22 December with the file contents embedded as base64. No entry pointer names them. 8 old partition groups in `partition.sqlite` still do, and I found nothing that expires a group (the schema only caps their number at 64). Proposal: expire a group no pin holds and no checkout has used for some days; that deletes files, so it needs a decision.

## Fix: `publication-collector-memory.patch` (group a)
- `collectNamedDigestsV1` (`🌳️state`) scans a file through one window of 64 KiB and copies each digest out of the bytes. What it holds no longer depends on the size of the store.
- On the live store, read only: 1,915 MB read in 1.1 s, resident size 18 to 86 MB, 8,663 digests, the same set as a Python scan over whole files.
- Test with fixture (`vectors.json`, key `named`) against a Python oracle that walks the parsed JSON: windows 75 to 65,536 bytes, no read larger than the window. `🌳️state/🟦️.test.ts` in a copy: 14 pass, 0 fail.
- The learned classes "stopped" and "segmented" are renamed (`…-windowed-…`): their 2,600 to 3,800 MB samples measured the old collector and would hold every reservation at the bound of 2,048 MB. The completed class stays, so the next reservation is the learned peak plus 10 %. The two tests that name the classes are adjusted; they were not run. No TypeScript type check was run.

## Until the patch is applied
`printf '{"atMs":4102444800000}' > "<checkout>/.🧬semio/🦑️repo/⚡️cache/implementation/contents/collected.json"`
The collector then finds a marker younger than a minute, for ever, and returns at once (checked on a copy: 47 MB, 0 ms). Only the collection of unnamed contents stops; `contents` is 70 MB today. Once per machine, not per session. Undo, and do so once the patch is in: delete that file.

## How it was measured
Watchdog at 950 to 1,000 MB inside bookings of 768 and 1,024 MB. Two of the runs went through `promoteLiveTreeV1` with `stage` and an isolated store: the promotion still collects against the SOURCE checkout, so those runs started the ordinary collection of the live store and the watchdog ended them while it was reading; nothing was written or removed there. That an isolated capture collects the live store is a defect of its own.

## Proof in live with the pause line (marker dated far ahead)
Run `20261223T082937314Z-88921-6itozk`: `repo test-file 🏛️sealed/🌳️state/🟦️.test.ts`, 09:29, promoted all kernels, ran the test (13 pass, 0 fail, exit 0). Largest process 910 MB, process tree 1,256 MB, sampled each second. Runs written from 09:29:26 to 09:38:54: 25, with the message: 0.

## Follow-up: how partition groups could expire (not implemented)
A group is one row per door and kernel list in `partition.sqlite`. A changed list makes a new row; the old row stays and protects the snapshots of up to 1 + `keepPrevious` groups. The 8 old rows were last promoted from 8 to 22 December.

Rule:
1. The row gets `usedAtMs`, set in the same transaction that publishes the group or pins a reader to it.
2. The collector, inside `withPartitionRootsV1`, deletes a row with no live pin whose `usedAtMs` is older than `partition.groupIdleMilliseconds` (policy, proposed 7 days).
3. The most recently used row never expires, so a machine back from holidays still has its group.
4. Nothing else changes: the next collection removes what only the expired row named.

A front door that asks for an expired list publishes it again by promotion, which is what happens today for a list it has never seen. A checkout snapshot that must stay runnable offline for longer holds a pin or a larger limit.

## Second patch: the collector takes its folder from its own store
`publication-collector-own-store.patch`, to be applied after `publication-collector-memory.patch`. `collectSealedStoreV1` lost its `workspace` argument: the folder and the partition roots come from the entry (`entry.store`, the new `entry.root`), so a wrong folder cannot be passed. It also fixes the same hole for declared snapshot roots, whose collection swept the parent store with the roots of the snapshot namespace.

Tests of the second patch, in a copy with both applied: store, sweep, partition retention, lifetime and state files, 62 pass, 0 fail (the new one reads `collector-owner.json`). No type check.
