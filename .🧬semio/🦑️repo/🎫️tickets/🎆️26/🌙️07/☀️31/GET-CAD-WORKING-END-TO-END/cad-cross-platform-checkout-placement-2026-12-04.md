# Cross-platform checkout placement and Linux retries

The signed content-store preview `c7bb12566421` finished after 121.336 seconds with its content-store class failed because the cache collector was busy. Zero bytes in that result is no reclaim estimate. The service then advertised a new session starting at 13:05:30.997 UTC, 21,849 accepted CAS writes, and a 21,131,470,789-byte CAS bound at 13:16:26.980 UTC. That was a genuine change from the earlier hard-reserve refusal.

The exact same two-file signed Linux preflight reached the scheduler after the restart. It returned zero compatible workers for the g1-m04 pin. A fresh signed census listed g1-m04 as a registered linux/amd64 worker with the checkout and test capabilities, a native Linux target, 12 action slots and no running tasks. The retried preflights returned the same placement refusal. They produced no native test census and no browser was submitted. Each retry now records its JSON and stderr under its own label. The evidence-file regression failed before that fix and all four watcher tests passed after it.

The scheduler inherited a requester's Rust toolchain and target even for a checkout that explicitly selected a different host. The Mac-to-Linux case failed red against the original placement function. Checkout scheduling now inherits host defaults while using the selected worker's local tools. Explicit toolchain and target requirements continue to match exactly. Ordinary compiler actions retain requester toolchain and target inheritance. A worker rejects a non-checkout command bearing the checkout protocol label. Eleven placement tests passed with 26,988 assertions. The neutral Linux and Windows cases use a SQLite oracle, and the existing Python oracle still agrees on 400 placement scenarios.

The live scheduler reported a newer generation during the attempt, but its running closure digest differed from the local closure and the live placement still declined. Platform acceptance therefore remains open. The next offer should follow positive evidence of live compatible placement or source convergence. The Linux x64 inventory includes only g1-m04.

## Test verdict delivery

A signed operation now renders the same localized refused-log notice as the checkout test client. The notice goes through the command's output callback once the result identity has been accepted. The missing-notice case reproduced red, and six signed-operation and replayable-content tests passed with 66 assertions.

The full local scheduler harness then reached the first optional refusal, but the next HTTP 507 stayed in the required-output outage retry loop until its 120-second deadline. Optional stderr now checks for an existing object and attempts delivery directly. Required output publication keeps the outage recovery window. The subsequent scheduler harness is live in session 55304 and has been held by the local memory warden. A positive final result is still pending. The earlier capacity-managed run ended with 38 passing tests and the same scheduler fixture timed out.

## Local startup

Dev CAD and Hub remain live. Port 6020 still refuses connections. The latest Dev graph retry restored 329 owner checkpoints and verified 1,615,077 memo rows. Native Engagement continues its actual Cargo build, without an executed-test census yet.
