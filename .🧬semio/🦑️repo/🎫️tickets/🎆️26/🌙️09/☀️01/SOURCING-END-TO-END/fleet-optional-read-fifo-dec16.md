# Fleet Optional Read FIFO Guard

The optional fleet denial marker and recorded unit-cost value previously used direct synchronous reads. Isolated real FIFO fixtures independently demonstrated that either read could wait indefinitely for a writer: denial timed out in `20261216T180414627Z-11728-ieiyis` and cost in `20261216T180426092Z-11931-ukkge3`. Each timed-out child was terminated by its own test supervisor; the active Hub was untouched. This does not establish that the real stalled wrapper opened a FIFO: its observed CAS scan found no such object.

Both paths now reuse `readLimitsFileV1`, the existing bounded physical reader that opens nonblocking/no-follow where supported and checks the opened descriptor is a regular file. The fleet schema declares a 4096-byte maximum for these optional metadata records. Missing, special, symlink or oversized records become the existing optional miss; valid finite cost records and fresh matching denial markers retain their behavior, as do stale and foreign denial markers. A stalled underlying filesystem can still delay a regular-file operation; this is not a general wrapper watchdog.

The language-neutral fixture and independent SQLite oracle exercise real regular files and POSIX FIFOs; regular cases still run on Windows. The fixture and neighboring fleet fallback tests passed 5/5, 35 assertions (`20261216T180608032Z-13177-ntqx6v`). No active cache, service or Hub process was changed and no build was started.

Changed files under `🗃️unit-cache/🛰️fleet`: `🧬️schema/🔣️.json`, `📡️client/🟦️.ts`, `🟦️.ts`, `🧪️tests/🪈️bounded/🔣️.json`, `🧪️tests/🪈️bounded/🟦️.ts`.

The combined regression check covering lane-image retention, orphan lane collection, stage tracing, FIFO-safe metadata reads, and remote fallback passed 48 tests with 319 assertions in `20261216T180849682Z-15317-5qexcs`.
