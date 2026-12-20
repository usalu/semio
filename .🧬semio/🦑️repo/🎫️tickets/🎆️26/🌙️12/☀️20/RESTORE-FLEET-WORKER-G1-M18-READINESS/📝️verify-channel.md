# Verify Channel

The TypeScript replica source launches a requested verification as an asynchronous promise and continues its normal turn rather than awaiting the complete comparison. The running replica may use a different implementation, so this source alone does not establish whether the current daemon has started the request or why the incoming queue was briefly unchanged. The original verifier remains live and has not produced a report.
