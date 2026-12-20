# Fleet Guest Preparation Audit

Fleet run 20261220T031624218Z-56809-0g6f7s exited 2 after 1800 seconds plus 180 seconds grace. The sole terminal diagnostic says it remained in preparing the pins and the lock; no compiler or worker verdict follows.

The phase is entered in remote-operation/🔌️client/🟦️.ts before remoteWorkspaceLockCurrentV1, remotePinsOfV1 and remoteClosureOfAsyncV1, and before the upload and execution phases. The coarse diagnostic does not identify which of those operations stalled. A local repo cargo build avoids this remote requester preparation but remains subject to Cargo ingress, pins, lock and capacity; no supported source-bound route that skips preparation was identified. Blocker g1-m20-242 records the failure.

Grid2D playground active stage request is generated with scan react and configured true, distinct from the earlier preconfiguration discovery. The stage dispatch calls playgroundGeneratedArgumentsV1 and subsequently the pipeline still requires component and engine stages; this is not a serving or browser verdict.
