# Scheduler Cold Bootstrap Proof

The scheduler executable built successfully but proof execution returned status 127. Directly invoking the compiled binary with `--semio-scheduler-source` revealed that it tried to execute that flag as rustc and failed with ENOENT. The build ingress supplies SEMIO_SCHEDULER_SOURCE_DIGEST at compilation, but the Rust entry point did not consume it or recognize the proof argument.

The scheduler now responds to the exact single proof argument with the compile-time source digest, and refuses the probe when no digest was embedded. Other arguments continue through the rustc wrapper. The pinned rustc was invoked through the authorized registered Python light wrapper for a focused local check: a binary with an embedded test digest returned that digest even with a forged runtime variable; an extra argument failed; a binary compiled without a digest refused the probe. Scratch binaries were removed. The canonical Cargo ingress remains to be rerun by the parent.
