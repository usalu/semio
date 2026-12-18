# Task Log Streaming

The scheduler follower previously allocated a buffer for every unread byte in a task log and returned all complete lines in one array; completion flush could repeat this for an arbitrarily large backlog. It now reads at most 65,536 bytes at a time and sends each complete line directly to the existing writer, including completion flush. It preserves snapshot size, UTF-8 decoder state, unfinished lines, tail behavior and same-file/hard-link replay suppression. No scheduler grant or parked transition was enabled.

A neutral 4,200,004-byte fixture is replayed through the real follower with an instrumented read port. SQLite independently counts newline-delimited records; the test checks all 600,000 lines, the final partial line and tail and confirms no physical read exceeds 65,536 bytes. The old implementation allocated a 4,200,004-byte input buffer for that backlog; the new largest input buffer is at most 65,536 bytes. This is a per-read bound, not an absolute process-memory bound: a single unbroken line and the retained tail can grow with line length, and observed RSS was not measured.

The focused direct Bun suite passed seven tests and 46 assertions through the ticket runner. Existing single-flight live replay and hard-link tests passed. No managed heavy job was started.
