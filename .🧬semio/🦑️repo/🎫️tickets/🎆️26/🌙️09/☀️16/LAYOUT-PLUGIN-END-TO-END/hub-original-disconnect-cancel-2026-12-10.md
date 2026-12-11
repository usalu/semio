# Hub Original Disconnect Cancellation

DocumentOriginalWork Drop now signals the existing cancellation flag and Notify and detaches its worker instead of aborting it. The worker can finish a pending read and explicitly close an opened source even after its response receiver is dropped. A workspace Tokio regression asserts that dropping the owner wakes a detached task; it is authored but unrun.

The isolated pinned-Rust harness extracted the actual Drop, cancel and next methods and passed its prior five queue cases plus direct Drop flag/wake assertion in 20261210T223329664Z-94335-12vmtl. Pinned rustfmt parsed the source in 20261210T223343002Z-94617-bgvy9j; formatting check returned 1 for compact-style differences.

This does not prove a real DB close or bound an already-stuck DB operation. A disconnected socket detaches one worker; for a still-live socket, repeated invalid requests must retain a tracked closing work item until terminal to avoid accumulating detached workers. The parent socket owner was notified. Generated Rust and binary were removed.
