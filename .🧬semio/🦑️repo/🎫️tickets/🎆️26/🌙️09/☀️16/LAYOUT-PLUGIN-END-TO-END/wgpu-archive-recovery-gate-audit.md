# WGPU Archive Recovery Gate Audit

The active renderer gate starts the exact published renderer and runs the browser journey with `SEMIO_WGPU_SMOKE=demo-archive`. The journey archive-only branch exercises a successful archive download, selection, and restoration in a new owner while preserving the original. It does not exercise user cancellation, partial picker reads, decode failure, or publication rollback. Its SIGINT/SIGTERM handling cancels the entire harness, not a document transfer. The independent SQLite proof checks only the renderer freshness predicate, not recovery. Consequently a passing gate cannot establish the requested cancellation or partial-transfer behavior.

The implementation is source-reviewed, not runtime-verified: `archive.rs` checks cancellation between picked-file chunks and around load, releases the browser picker token, and uses an unpublished-instance drop guard. The range reader rejects a short answer. The frame pump refuses cancelled completed transfers and the publication route attempts to restore the previous panel on a failed refresh, retaining the staged instance if rollback leaves it mounted. These checks do not prove the host actually delivers the intended outcomes under failure or concurrent cancellation.

Ownership: shell doc-open archive and browser file range code own transfer and cleanup; shell frame-pumps and command-dispatch own publication and rollback; the ticket browser journey owns end-to-end gate coverage.

Downstream checks on the exact freshly published renderer:

1. During a multi-chunk picked archive read, cancel the document task after at least one successful range; verify the token is released, no new owner appears, the source contents and owner remain intact, and a subsequent import succeeds. Inject a short range and a truncated or malformed archive and assert the same cleanup and error recovery.
2. On native, cancel during observed archive loading and verify the unpublished instance is destroyed, the source remains usable, and a subsequent import succeeds. Exercise cancellation of export before presentation and during the supported file transfer boundary, inspecting the destination for a partial file and the task outcome.
3. Force the first import publication refresh to fail and verify the prior panel and owner are restored and the unmounted staged instance destroyed. Force rollback refresh to fail after the imported session mounts and verify its ownership remains retained instead of destroying a live instance.
4. Complete export and import with real downloaded bytes, verify the restored contents in a distinct owner, then edit the source independently and verify the imported content remains unchanged. Run the corresponding native and wasm compilation checks before the mounted tests.

Evidence: `wgpu-renderer-archive-gate.py`; `wgpu-renderer-archive-proof.py`; `browser-journey.mjs` archive-only branch; WGPU staging doc-open `archive.rs` and `open.rs`; WGPU staging actions dispatch-app-switch and frame-pumps. No builds or tests were run for this audit.
