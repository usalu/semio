# Hub Native Cleanup Actual-Source Check

The ticket harness extracts the current Hub `close_query_call` source verbatim, compiles it with pinned nightly Rust against isolated call, permit, and executor stubs, and runs six language-neutral cases. It passed Complete, Pending then Complete, output withheld on cleanup fault, preservation of a retired failure alongside the primary, repeated Failed parking, and 64 no-progress Pending turns parking. An independent Python/SQLite query agreed on the six fixture outcomes.

This checks the real Hub function's branching and output/permit handling with controlled stubs. It does not execute the real Source, guest, runtime, recovery permit, or prove that a parked owner can later retire. The harness and fixture remain in this ticket; the generated Rust source and binary were removed.
