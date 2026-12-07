# Compiler image reclaim while builds hold the cache

The Layout build exposed repeated scans of a compiler image still below its soft watermark. One scan measured 8,327 units held by active compilers and removed none. The image had about 24 GiB free with a 26.8 GiB soft watermark. Each scan still measured the unit store and competed with compilation for CPU, memory and disk.

A recent completed scan now suppresses an automatic repeat for two minutes while the image satisfies the existing room threshold. Below that threshold, the existing 30-second cross-process interval still applies. Both the initial check and the check under the shared reclaim claim use the current free space, so newly diminished room shortens the effective delay. Hard admission and manual collection use their own paths.

The actual reclaim suite passed 19 tests and 191 assertions. Its independent SQLite oracle covered room after the earlier interval, exact expiry of the new interval and loss of room. Scoped whitespace checks passed. The active browser watcher loaded its build code before this change. A process observation at 11:53 CET showed the final Layout WebAssembly compiler had accrued 66 more CPU seconds since 11:52 CET. The broker blocks new admissions during a freeze and the compiler continues inside its existing grant.
