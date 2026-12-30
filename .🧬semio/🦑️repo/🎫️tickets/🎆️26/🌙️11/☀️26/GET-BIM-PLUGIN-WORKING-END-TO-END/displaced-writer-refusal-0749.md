# Displaced typed writer refusal

The typed-operation publication ladder called a missing `ToolOperations::refuse_displaced_write` while an archive load was in progress. Five authorized peer copies of the owner agreed on SHA-256 `04ed11c9566bc02dca878d87a8dc3f6384b3d3acda33703c833ea3cbc98eb526` and none supplied the method.

The implementation selects at most one mounted artifact writer, preserves the archive issuer, committed or handed-off work, already cancelled work and retiring operations, and cancels through the operation's exact retained cancellation lease. Existing publication and retirement ladders continue to own the resulting cancellation. A missing required lease is an error. Seven neutral selection vectors are consumed by a Rust unit test; Ajv independently checked their selection verdicts, receipt `20261227T074946642Z-9576-8kkzr0`. This is selection-oracle evidence only: native compilation and retained-operation integration are pending.
