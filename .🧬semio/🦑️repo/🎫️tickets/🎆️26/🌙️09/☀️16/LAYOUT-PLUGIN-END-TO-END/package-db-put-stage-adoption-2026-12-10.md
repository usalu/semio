# Package DB PUT Stage Adoption — 2026-12-10

The filesystem PayloadPut now retains an operation-keyed, generation-guarded PayloadSessions permit. Each scheduler turn appends at most one DB I/O page, incrementally derives the BLAKE3 address and yields. Commit verifies the declared extent, uses the existing canonical payload path and incrementally verifies an already present object. The operation releases the permit after completion; operation cancellation and backend close abort retained stages. Empty payloads follow the same commit path. The DB interface and Hub route remain unchanged: the HTTP request is still materialized and bounded by the existing route behavior. This is not a streaming HTTP upload, Store admission, or a GC fence.

The neutral payload-stage fixture provides the independently established BLAKE3 address and range oracle. Added checks cover an unaddressed stage cancelled before commit, repeated publication and the actual PayloadStorage duplicate PUT. Existing tests cover bounded stage chunks, corrupt existing payloads and permit generations. The coordinating agent owns Rust compilation and test execution; no successful Rust test is claimed here.

Files changed: filesystem payload-stage implementation and tests, fs-executor, fs-task-executor, and filesystem payload integration tests.
