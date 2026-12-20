# Native Owned Cargo Attempt Lifecycle

CommandScope can now report the PID actually launched under a checked live reservation and the status after the physical child owner settles its full tree. It checks custody before configuration and again before spawn. The process owner reports settlement only after it has waited on the child after descendants settle. The regular command path uses the same implementation with no observation callbacks.

The mounted Rust test uses a real test executable for the success path and exercises configuration refusal, custody loss, and cancellation before spawn. Its shared fixture requires matching PIDs at both successful observations. On pre-launch refusal and cancellation it expects no observations. SQLite independently matched the four neutral decisions. The changed Rust files parsed with the pinned formatter. Full native execution remains pending.

This supplies a lifecycle boundary for the Cargo attempt registry. A broker peer still needs the actual process birth identity and membership under the owning attempt. Only the authenticated attempt can transfer a pending memory request at an explicit retryable handoff. The current tool dispatch has not enabled the handoff.
