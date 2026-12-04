# Grouped Source Custody Handoff

Before preflight, a full grouped run may pin the candidate’s `-source-consumers.json` contract: exactly three distinct portable controller run tags. The grouped tag must equal the identity plus `-browser`. An absent contract retains the existing behavior; `PROCESS_ACCEPTANCE_SOURCE_CONSUMERS_REQUIRED=1` requires it. Invalid or missing required contracts fail before preview and record an invalid-contract custody receipt.

Cleanup stops the preview and atomically publishes the actual grouped terminal status before waiting for every consumer’s newline-terminated controller status. It checks the original contract bytes throughout, waits at most 86,400 seconds, prints progress, and writes a separate atomic custody receipt. Termination cancels the wait and reaps its child. A custody failure makes an otherwise successful shell fail without changing the grouped verdict. The source publisher therefore retains its source while dependents finish.

Focused regression: `test-source-custody.py`, `test-grouped-phase.py`, and `test-grouped-guard.py`. Tests use simulated controllers and no live browser starts.

Contract admission failures use the reserved `source-custody` group phase. A failed atomic group receipt skips the consumer wait and records `group-receipt-failed`. The custody budget covers serialized Viewer and Chromium controller budgets.

The V10 retention-only holder is live under PID 16464. It acquired the exact V10 lane, recomputed the sealed digest, and will keep the lane through the cold, mounted Viewer, and Chromium terminal receipts.

The already-running V11 controller will invoke the updated grouped shell after publication. The V11 contract registers `full-d1204-cold-viewer-v11`, `full-d1204-viewer-v11-held`, and `full-d1204-chromium-v11-held`. The two prior V11 companions were still waiting for publication and had no children. I stopped them after checking that their replacements were live with `--group-phase`; their cancelled receipts are retained under the original tags. No build or browser run was restarted. The new companions use the exact atomic `full-d1204-wasi-viewer-v11-browser-group.status` and the isolated candidate artifacts.

The independent verification reran the Viewer, Chromium, source-custody, grouped-phase, and grouped-guard suites. V11 has a live sealed-source holder and remains at the first component preflight; the live browser handoff has not yet been reached.


The custody report now retains each validated terminal receipt and records whether all three consumers passed. A completed custody wait with a failed consumer releases the lease and records that failure explicitly. It does not turn a custody release into a passing test result. The terminal reader accepts Unix and Windows line endings and continues to wait on partial writes. The four focused custody tests passed.

### Suspension sample

The active V11 source owner appeared stopped in the 19:22 CET poll and resumed by about 19:24 CET. The owner command uses ordinary hold mode with only the V11 tag. That mode completes its scheduler capture ticket at sealing and keeps its exclusive source-lane lease through the in-process holder. The snapshot directory, closed manifest and owner-generation record remained present. The lane lease has no heartbeat or elapsed-time expiry while the owner process lives. No manual resume or release was needed.
