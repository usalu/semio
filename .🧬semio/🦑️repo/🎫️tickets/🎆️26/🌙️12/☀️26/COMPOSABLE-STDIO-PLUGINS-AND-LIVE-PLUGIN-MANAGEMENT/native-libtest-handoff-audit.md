# Native libtest executable custody

Correction: an existing owner does support this exact class of executable. `repo/.../🏃️process/🦀️cargo/🧪️testing/📦️executable/🟦️.ts:43–60` compiles the selected library or integration test using `cargo test --no-run`, validates the uniquely selected compiler artifact, pins its executable and holds its artifact lease during the child execution. The earlier conclusion that no owner exists was incorrect.

A clean extension is to factor the line-56 held-consumer block into `withRepositoryCargoTestExecutableV1`, passing the pinned executable and genuine issued control to a callback; implement the existing public run wrapper through that callback. The callback remains inside compiler lane, Cargo build lease, compiler workspace shared-write, compiler capacity and input scopes. Prepare Hub publication and native runtime before entering the callback; do not start nested compiler or runtime materialization inside it. Limit the callback to credential issuance and the protected child, retain its artifact lease until child drainage, and preserve cancellation and cleanup. Existing executable `runtime-selection` and neutral selection fixtures can cover the factored callback and wrapper.

Read-only source inspection; no builds or product edits.
