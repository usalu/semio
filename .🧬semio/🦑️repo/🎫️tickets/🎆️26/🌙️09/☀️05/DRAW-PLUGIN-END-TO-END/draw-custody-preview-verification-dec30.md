# Draw preview stability and browser storage recovery

An unchanged library preview keeps its displayed image when a metadata change triggers a reread. The mounted test renames a document in the real memory store and verifies the preview URL is retained. A separate controlled case changes bytes without changing the saved revision and verifies that the image is replaced. The byte comparison is bounded by the existing thumbnail size policy. [Library preview verification](draw-library-preview-stability-dec30.md)

The mounted attachment refusal exposed a missing release-receipt argument in custody recovery. Cleanup now forwards the checked acknowledgement to the retiring journal entry. The shared storage changes also prevent recovery from completing while a document remains and preserve the original storage quota error if an abort coincides with that failure. Tests distinguish a fully released holder from a partial acknowledgement and validate the shape through the canonical schema with Ajv. The writer protection checks now cover denied Web Locks, a silent channel during a protected mutation, and takeover from an unresponsive editor. [Writer protection verification](draw-writer-mutation-guard-dec30.md)

- The initial broad BrowserStore run had 17 failures during shared contract convergence (`20261230T031559287Z-26970-9exfpa`).
- The current BrowserStore suites passed 151/151 (`20261230T032026569Z-69721-o5ikwz`), excluding the separate Chromium suite. Coverage includes corrupt retirement, cancellation and quota precedence, reservation fixtures, and delete locking.
- The mounted preview and adjacent library suites passed 90/90 with the receipt repair (`20261230T031552715Z-23698-ie9fub`). The shared handover API now returns its new completion value to the library. The mounted run against the converged API also passed 90/90 (`20261230T032128562Z-3377-stu6xk`).

No candidate was promoted to the Pages folder. The original build and Chromium sessions remained live in host admission.

The managed Draw frontend output last dated December 28 still has no frontend source witness. This confirms it cannot serve as the fresh production candidate.
