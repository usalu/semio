# Native GIS Recovery Watcher Verdict

The watcher previously returned exit status 0 when its deadline elapsed, on cancellation, or when the managed warm child succeeded without a current publication receipt. The receipt reader is authoritative: it validates the publication and emits a current-publication JSON record only when it is current.

The watcher now returns 0 only after a successful current receipt read, including a fresh read after every completed warm child. It emits `native-mcp-recovery-timeout` with status 124 at the deadline and `native-mcp-recovery-cancelled` with status 130 for SIGINT or 143 for SIGTERM. Each observation, warm attempt, and pause is bounded by the overall deadline and cancellation; subprocess observations retain their existing eight-second limits and existing managed tool options.

Validation: `SEMIO_LANGUAGE=en repo tools exec --light node -- --test <ticket>/watch-native-gis-store-recovery.test.mjs` passed six tests. Fake dependencies and time cover current receipt, warm success with and without a fresh receipt, cancellation, a hung observation at deadline, and cancellation of a hung observation. Before the change the test failed because the watcher did not expose a testable verdict function.

The already-running watcher was not stopped, replaced, or restarted. Its process retains its previously loaded code and must not be interpreted as having this corrected verdict behavior.
