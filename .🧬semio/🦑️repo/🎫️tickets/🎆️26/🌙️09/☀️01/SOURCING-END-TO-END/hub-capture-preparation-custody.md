# Hub Capture Preparation Custody Candidate

Hub prepares the live workspace and then captures it without retaining preparation custody. The preparation implementation queues `cargo-preparation:${root}` in `storage.leaseDirectory`, taking it exclusively for recipes, membership writes, Cargo update and fetch. `repositoryCargoPreparationStorageV1(workspace, authority.codeRoot)` selects `repositoryLeaseDirectoryV1(workspace)`; the Hub invocation passes `workspace` as the preparation root. The matching capture reader therefore uses that exact storage directory and root, not the snapshot root or compiler target directory. Only writers using that same queue participate; arbitrary peer edits and separately coordinated lockfile writers remain detectable by the existing snapshot validation and retry, not excluded by this proposal.

Candidate at the existing capture call, after preparation has returned and inside each retry attempt:

```ts
const lease = await acquireQueuedResourceLease({
  directory: storage.leaseDirectory,
  resource: `cargo-preparation:${workspace}`,
  mode: "shared",
  owner: randomBytes(16).toString("base64url"),
  signal: phaseControl.signal,
  control: phaseControl,
});
let snapshot;
try {
  snapshot = await captureCheckoutSnapshotV1({workspace, signal: phaseControl.signal, onProgress: event => report(event.text), onEvent: report});
} finally {
  lease.release();
}
const attempt = await withContainedIssuedResourceControlV1(phaseControl, control => build(snapshot.root, control));
```

Import `acquireQueuedResourceLease` from the existing leases interface; `randomBytes` is already imported in Hub execution. Factor the key/acquisition into the Cargo preparation owner if this has another caller, so key and directory identity cannot drift. This does not hold a continuous lease across preparation and acquisition: a writer may complete in the gap, and capture observes the resulting tree. It only excludes cooperating exclusive writes while snapshot inventory, copy and stable-tree validation execute. Releasing in `finally` before build avoids a nested Cargo preparation claim and admits writers while compiling. Retry reacquires per attempt; abort reaches both queue acquisition and capture.

The queue classifies `cargo-preparation:` as `cargo-coordination` rank 2. Capture invokes physical filesystem observation, copying, holder bookkeeping and pruning; inspection of the capture implementation found no queued resource-lease acquisition or user-supplied nested callback in this call. Snapshot `afterCopy` is absent here. Preparation scope has returned before the reader is requested. The outer caller’s actual held leases still determine admissibility, and a production integration test should exercise that actual issued control; no new rank edge is implied by the physical capture itself.

This is a candidate only: no production file or live process was changed. Verify with a real queued writer blocked during capture, release before build, abort while waiting and during capture, and snapshot validation on uncontrolled peer edits. The lock protects only the same directory and exact root string, and cannot guarantee the prepared dependency receipt remains valid after an intervening writer; existing build-time preparation and checks remain responsible for that.

The accompanying ticket-only test is unverified: `repo test-file` was stopped while the edit-health gate waited for unrelated broken concurrent edits. It exercises real queue contention and cancellation against a small physical capture, but it does not yet test the candidate inside the real issued Hub control. No result is claimed.


## Applied verification

The Hub now uses the shared preparation lease for the capture and releases it before the native build. Managed Bun ran the physical contention fixture and the existing explicit snapshot Host suite together. Both passed with 66 assertions. The fixture proves the shared queue blocks a participating writer while making a real checkout image, permits that writer after release, and cancels a waiting reader without leaking the queue. The already-running full Hub was launched before this change. A later canonical capture will exercise the new code with the full Hub invocation.
