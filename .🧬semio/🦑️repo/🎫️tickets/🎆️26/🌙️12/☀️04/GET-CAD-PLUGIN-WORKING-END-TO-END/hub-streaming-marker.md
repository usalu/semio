# Hub Streaming Completion Marker

The runner retains bounded stdout and stderr tails under both byte and line allowances. A separate constant-memory counter examines the full decoded stdout stream and counts exact marker lines across chunks, including CRLF; it rejects a marker embedded in a long line and preserves the previous EOF behavior. The owned channel and original cancellation control remain in use. The runner requires exactly one marker independently of whether that marker survives in the visible tail; final test output remains in the tail. A discarded marker is not reprinted, so diagnostics cannot duplicate it.

Focused output and completion tests passed 4/4 against snapshot `714d6d85dc31`, covering 1.2 MB on each stream, split marker and CRLF, oversized nonmarker line, line-bound tails, and the existing marker corpus. That snapshot preceded the final exact-count and SQLite oracle refinements; a final output-suite rerun was started against those changes.
