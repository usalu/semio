# Connected Archive Staging

Connected activation now selects the adjacent gzip archive only when the corresponding raw custody file is absent. The stripper streams gzip into one buffer bounded by the receipt raw size (maximum 512 MiB), verifies exact byte count and SHA-256, and checks regular single-link archive and directory identity before writing stripped output. Reseed and the post-transpile custody recheck stream the archive without retaining its raw bytes. Existing raw inputs and PDF/browser proof checks remain.

Each stripped input is removed in a finally after awaited transpilation. This prevents accumulating both inputs, but one nearly raw-sized temporary still needs free disk space. The separate managed real archive checks reported Space 162116112 to 162115871 bytes and Stdio 246760330 to 246760089 bytes to /dev/null; no full activation is claimed.

Focused tests passed: 2 tests, 25 assertions covering raw preference, absent raw fallback, exact gzip digest and size, malformed/truncated data, symlink rejection, no output on failure, and temporary cleanup wiring. Python gzip and hashlib independently validated the fixture. The activation script parses successfully. No real artifact was expanded by these tests.

A malformed repo/bun command accidentally triggered a short sealed-snapshot promotion attempt; it stopped with ENOSPC and missing stdin, and did not run activation.
