# Snapshot worker cancellation while input remains open

A client can stop while still owning the write end of a request pipe. Eight Rust snapshot workers waited for end-of-file before observing an interrupt. The first failing executable consumed a partial request and was still running after the two-second test deadline. Fixing the three newest workers exposed the same failure in the source inventory worker.

The workers now use the shared bounded, interruptible stdin reader. Each protocol retains its byte limit and timeout. Cancellation exits with status 130 before publishing a response. The portable test writes a single byte, waits for the operating system to confirm consumption, keeps its writer open, then interrupts the child. Its POSIX path uses FIONREAD and its Windows path uses PeekNamedPipe. Only the macOS run is qualified here.

Frozen development executable 8807728766dc passed all eight interruption cases in 32.8–39.5 ms. Four positive suites exercised inventory, digest, manifest and frozen selection with 19 tests and 129 assertions. Their fixtures were loaded from sealed source 08036a712e99. After the batch-copy protocol advanced to v2, the new fused executable f8feba135ca6 passed the eight interruption cases again in 36.2–44.4 ms. Every interrupted process produced empty stdout. The successor release still needs platform checks.

Receipts are in the ticket’s generated routes directory under snapshot-all-held-input-red.log, snapshot-all-held-input-green.log, snapshot-all-input-positive.log and snapshot-fused-held-input-green.log. The neutral corpus and its Python checker live with the inventory tests.
