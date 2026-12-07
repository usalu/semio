# Artifact panel row publication after reopening

The Chromium selection journey first observed both pages and all three demo frames. It completed the independent Window Options page check. After closing Artifact, selecting Page 1 in both windows, reopening Artifact and focusing Preview, it timed out on the same Page 2 row. The failure screenshot shows open Pages and Frames sections with no children. Both canvases still paint the document. The console contains no error for the row failure.

The tree observer’s last-source cleanup reports an empty demand list. The host scheduler retains the expanded and previously measured section keys while serving no rows for them. A guest refresh during closure can therefore publish an empty body. The observer should republish demand when it remounts. The captured report does not yet show whether the remounted tree had measured section geometry or whether the refresh reached the guest.

The journey now records the row lists plus each windowed section’s total, served offset, served length and DOM height at panel reopen and Preview focus. It keeps the original row requirement. The queued browser suite runs this check on the next verified publication.
