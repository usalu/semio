# WGPU Readiness Log Polling

The active mounted WGPU runner's log was 24,045,895 bytes at 14:06 UTC on Dec 5. The previous loop read and decoded the entire log on every poll, followed by a pause of up to one second. A 24 MB log read once per second corresponds to about 81 GiB of logical reads per hour at that size. The figure estimates logical reads and allocations. It is not a physical disk measurement.

The next mounted launch checks a rolling readiness marker on the opened log descriptor, with a 64 KiB buffer and enough trailing bytes to cover a marker split by a read or a write. It keeps polling the authenticated live listener after finding the marker and rejects an observed truncation. For a prepared cut, the launcher reads the full record once from that same descriptor after the owner has proved listener readiness. The marker alone grants no authority.

Five focused tests passed for append sequences, a read-buffer boundary, retained descriptor position and truncation. The independent SQLite oracle validates the language-neutral append fixtures. The readiness, launch-policy and cleanup suites together passed 17 tests with 108 assertions, and the launcher passed Bun transpilation. The existing mounted owner continues to run its already-loaded code.
