# Sealed promotion: a staged candidate lost to a peer's collection

## Symptom

`SEMIO_REPO_SEAL=promote repo cache status` ended every time (4 times, Dec 8 03:05-03:17) with
`Not promoted: a peer moved the pointer after the candidate was staged ...` (`rolledBackMoved`),
so live fixes never reached any command on the machine.

## Cause (confirmed)

`commitStagedSealedV1` returned `status: "moved"` from its early return
`if(!loaderStored||!snapshotStored)`, i.e. the staged snapshot was gone, not the pointer moved.
The `movedRefused` text was never printed because the pointer comparison was never reached.

The staged snapshot is removed by `collectSealedStoreV1` of a peer promotion, through the
budget sweep (`sweep(..., age 0, budget)`):

- `.🧬semio/🦑️repo/⚡️cache/implementation` holds 3.1 GB, the policy budget (`maximumBytes`) is 512 MB.
  Every entry keeps ~50 MB snapshots, so the store is permanently over budget and every
  promotion's gc runs the budget sweep.
- That sweep ignores `quietMilliseconds` (it removes oldest-first with age 0) and only protects the
  current pointer, `previous` and partition roots. A freshly staged candidate is referenced by
  nobody until its commit, so it is the first thing a peer's gc deletes (snapshot and receipt;
  the loader too when it is unreferenced and old).
- Reproduced with the new regression test before the fix: with `maximumBytes: 1` and a staged
  candidate, a peer promotion on the same entry removed `<digest>.json`; the commit then answered
  `moved`.

`snapshotIntactV1` was not the cause (a staged snapshot is written whole, mode 0444).

## Fix

`📤️promotion/🟦️.ts`:

- Staging lease: `leaseStagedSealedV1` writes `<digest>.<pid>.stage.json` (digest, loader, the
  digest it was staged against, pid, time) before the candidate's snapshot and loader are
  published (in the lock, only for `stage`). `liveStageLeasesV1` is honoured by both sweeps of
  `collectSealedStoreV1` (entry sweep, loader sweep and the cross-store budget sweep): the
  candidate, its loader and the `basedOn` snapshot (needed for the rebase tree comparison) are kept.
- The lease expires with its owner: a dead pid or an age over the new policy value
  `stageLeaseMilliseconds` (2 h, above the 1 h verification maximum) protects nothing and is removed
  by the next collection. No heartbeat or cleanup is needed after a crash.
- The commit releases the lease when it ends `promoted` or `unstaged`; `discardStagedSealedV1`
  releases it on rollback.
- A missing stage now ends with its own status `unstaged` (not `moved`). In
  `✅️verification/🟦️.ts`: `sealedCommitFailureOfV1("unstaged") = "stage-missing"`, verdict reason
  and failure type `stage-missing`, text key `rolledBackStageMissing` (en and de in `🔣️.json`,
  schema extended, plus `stageLeaseMilliseconds` in policy and schema).
- A genuinely moved pointer keeps the existing paths unchanged: `already`, `restage`,
  `rebase` (non-intersecting peer changes, committed without re-running the suites) and `refuse`
  with `movedRefused` (intersecting). The rebase now has its trees available because the lease
  also protects the `basedOn` snapshot.

Python oracle `✅️verification/🧪️tests/🐍️.py` and the vectors in `🔣️.json` were extended
(`stage-missing` reason, `unstaged` failure, key) and regenerated.

## Regression tests (`✅️verification/🧪️tests/🟦️.ts`)

- staged while the store is over budget, survives the gc of a concurrent peer promotion and commits;
- peer moved the pointer with subsumed changes: rebase applies and the commit and discard release the lease;
- a lease of a dead process protects nothing (snapshot and lease collected), commit yields `unstaged`;
- `stage-missing` has its own reason, key and bilingual text different from `moved`.

## Verification

`repo test-file` on the sealed suites: verification (21), store, interleavings, partition,
workspace, processes, exit, status, establish, closure all pass.
Not caused by this change: `🧪️tests/🚦️trampoline` fails one assertion on the text of
`🚪️entry/🟦️.ts` (`Captured door requires its declared role`, a peer edit), and
`🌳️drift/🧪️tests` reports "declares tests but ran none".

## Note for the live machine

The store of this machine is still 3.1 GB over a 512 MB budget; the lease only guarantees
correctness, it does not shrink it. The next successful promotion will take the new sealed
implementation; until then the old gc keeps running, so promote once more with
`SEMIO_REPO_SEAL=promote`.
