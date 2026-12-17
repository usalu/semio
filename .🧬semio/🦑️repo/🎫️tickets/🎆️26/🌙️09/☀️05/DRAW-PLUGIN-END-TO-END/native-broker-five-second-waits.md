# Native Broker Five-Second Waits

The active lane event log shows near-constant 5,0xx ms publication and roughly five seconds of precompile time for small crates. The TypeScript unit wrapper sends probe before taking a compile slot and recall after compiling, each through a broker request with a 5000-ms timeout. The publish timestamp starts before the recall.

Native repo cargo sets SEMIO_BUILD_BROKER and SEMIO_BUILD_PASS to its Rust broker. That broker accepts only initial admit operations. Its listener spawns a reader thread holding the original socket; when serve rejects a probe or recall it drops the cloned writer but leaves the reader waiting for EOF, so the client sees neither a reply nor EOF until its timer expires. The measured barrier matches this source behavior; the active socket was not instrumented. The Rust broker's Book keeps aggregate completion count and observations, not the complete UnitRecord needed for a truthful provenance reply.

Disabling the TypeScript replay option does not avoid the preview or verified-input recall, which resolve the compiler broker directly. The already-running process cannot be safely reconfigured by changing a parent environment. A future-run correction should implement the supported preview/recall protocols or explicitly reject unsupported operations promptly while leaving actual admission checks intact; a null provenance response must not be presented as a verified record. No running work or source was changed in this audit.


## First-frame transport repair

The native broker validates its initial frame before starting the background reader, and passes the same buffered reader into admitted sessions. Unsupported operations and malformed first frames now release both socket halves without waiting for client EOF. The socket regression covers four unsupported frames and coalesced admission, heartbeat, RSS and completion; the independent Python socket oracle returned `{"closed": 4, "completed": 1}` via `repo tools exec --light python3`. The MCP test route failed to start its backend (`Closed release source receipt required`); the exact Rust test was resubmitted through the `repo test-rust` CLI and selected the broker crate. It waited for host memory admission in lane p76c08 without compiling and was cancelled (exit 130) to give the resumed Draw run priority. It still needs a run through the patched launcher once capacity permits. Existing running brokers are not restarted.


## Patched launcher verification

A live patched broker closed an unsupported recall in 7 ms and probe in 59 ms with the client write side open. The exact focused `repo test-rust` invocation reached compilation under the patched launcher with one job but exited 1 before running any test: three E0600 errors in the separately authored scheduling test at lines 428, 431 and 432 assert a boolean from `Shared::schedule`, which currently returns `()`. The socket regression therefore remains unverified by Rust.


The stale scheduling test was updated to assert the running-entry state after each scheduling call, preserving its three state checks without changing production scheduling. A subsequent one-job `repo test-rust` run passed both that test and the first-frame socket regression: 2 passed, 0 failed (0.35 seconds; exit 0).
