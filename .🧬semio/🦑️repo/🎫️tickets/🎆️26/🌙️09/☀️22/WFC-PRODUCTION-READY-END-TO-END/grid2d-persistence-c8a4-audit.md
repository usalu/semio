# Grid2D packed persistence acceptance: c8a4f9a8

Candidate: `/Users/ueli/Documents/wfc.semio-tech.com`, receipt SHA-256 `c8a4f9a8d3e96a8941a553b479af3ab4f7a1b878e63b8a748a84bd486d58554b`. Both runners validate the candidate manifest and file digests before serving it.

- Chromium local reopen/import: shell ready, but no visible saved state appeared within 120 seconds (repo run `20261228T020328498Z-86698-k0kwp3`). A diagnostic retry found zero elements with any `data-semio-save-state` after 30 seconds (`20261228T020554265Z-92134-ojb98m`).
- WebKit local reopen/import: same missing save-state elements after shell readiness (`20261228T020656057Z-96649-yvbybt`).
- Chromium two-tab: first tab ready but no saved state after 120 seconds (`20261228T020409610Z-87827-b84a3e`); second tab and handover were not reached.
- Diagnostic Chromium run without the saved-state gate exported the baseline and submitted create-tile, but its next JSON export could not select the live format option (`format:no-live-option`, `20261228T020752664Z-98350-3xy0u4`). This is not evidence that the mutation persisted or failed; the command issue needs investigation.

The receipt-listed JavaScript and HTML contain no literal `data-semio-save-state`, `browser-follower`, or `Edit here`, whereas the current `BrowserSaveStateV1` source explicitly renders the marker and takeover button. This suggests the packed browser document library is absent or not wired, but requires tracing the build inputs to establish cause. The shell text had no save indicator in either engine. Persistence, import reopen, exclusive writer roles, and takeover remain unverified. No production checkout files were changed.

The local-reopen harness now prints visible document state on a timeout while retaining its 120-second threshold. `wfc-packed-persistence-diagnostic.ts` bypasses that precondition only for diagnosis; it is not an acceptance test. Blocker `g1-m20-1110` records the failure.
