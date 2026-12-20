# Inference Result Source

Restored the captured source on the completed guest run in `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/💡️inference/🏃️run-handler/📥️result.rs` and passed it directly from the validated guest outcome in `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/💡️inference/🏃️run-handler/🦀️.rs`. The existing workspace store continues to match declaration, subject and content stamp and publish under the job registry winner.

Added a focused test that checks source, authority generation, revision, declaration, and payload survive completion. Searched all `completed_guest_run` calls and `GuestInferenceRun` initializers under the MCP tree; the production call and both tests use the new arity and the sole initializer includes the source. No compiler or test was run separately while the parent native build is running.
