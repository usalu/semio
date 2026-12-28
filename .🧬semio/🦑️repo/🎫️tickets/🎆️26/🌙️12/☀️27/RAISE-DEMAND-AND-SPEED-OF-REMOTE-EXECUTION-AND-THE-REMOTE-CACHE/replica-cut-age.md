# ✂️ How old may the replica cut be? (27 December, by reading)

`.cache/f/replica-cut.json` on the requesting machine says what its replica has applied. A job sends it along as the state a worker must have at least. A cut that is too old asks for too little.

## Answer

**The limit is right and must not be raised.** It is 30 s (`REPLICA_CUT_POLICY_V1.freshMilliseconds`); the 60 s are another check, the age of a worker's report.

- `test-file` on a worker: the content of the test file and of what it imports is not compared with the requester. The worker calls `awaitCheckoutRevisionV1` with `fileSha256:""` (`🛰️remote-operation/👷️worker/🟦️.ts`, "waiting-on-worker"). Compared are the pins (locks) and overlay files, for Cargo also the closure.
- So the cut is the only thing that keeps a test from running on an older state and coming back green.
- A heartbeat that only renews the time while git works would be wrong too: changes made on this machine in the meantime are not in the cut, and it would claim they are.

## Cause of `no-cut`

The daemon (Rust, `🔁️replica/🏃️daemon/🦀️.rs`) writes the cut once per pass of its single main loop. Git runs in the same loop and is waited for, up to 10 minutes (`🌿️git/🏃️runner/🦀️.rs`, `runMilliseconds` 600000). While git reads a 9 GB pack, no change is taken in, none is published, and the cut ages.

## For the next native binary

Move the git work off the main loop: a thread or process of its own that hands over results; the main loop keeps taking in and publishing changes and writes the cut every 2 s. That also ends the pause in the replication itself. A test holds git for two minutes: the cut stays below 30 s old, and a file changed in that time arrives.

## Without a binary (TypeScript)

1. The requester waits 30 s for a fresh cut and then gives up. It may wait longer, up to the job's own waiting time: waiting is safe. Goes into `refusal-reason-stage`.
2. The requester sends the digest of the test file, and the worker compares it. That closes the gap for the file itself, not for its imports. A stage of its own, later.

Not checked: whether another place compares the imports of a test; whether a `test-file` in the past ran on an older state.
