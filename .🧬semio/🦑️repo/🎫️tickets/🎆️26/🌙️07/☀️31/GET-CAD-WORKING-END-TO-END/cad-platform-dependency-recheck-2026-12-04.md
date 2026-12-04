# CAD platform dependency recheck

The published Windows readiness timing marks dependency attempt 199 as timed out, with the last counted activity at `javascript-preserving-source:326`. Attempt 200's latest observed dependency output reported 1,153 seconds in source capture after walking 208 files. Its readiness record was stale at the sampled time. The earlier attempts and current record do not give a new Windows preflight or browser verdict.

The dependency preservation reader already reported its initial endpoint scan. The physical replay of ancestors, parents and endpoints used synchronous metadata checks with no progress checkpoint. The reader now publishes a distinct monotonic exclusive count for successful rechecks and yields every declared progress batch. Its maximum is 73,728 checks, from 65,536 ancestors and up to 4,096 parents and 4,096 endpoints. The tool setup watchdog and process progress routing recognize that signal. Existing metadata comparisons and failure checks still run.

The production reader fixture passed with 1,399 assertions, the tool preparation watchdog passed 15 tests with 189 assertions, and the invocation progress suite passed 26 tests with 1,336 assertions. The first attempt to run the reader fixture before the fix was killed by the local warden. A Windows retry has yet to confirm whether the replay explains the repeated remote stall.

Linux g1-m04's tools stage reported 194,768 free inodes against its 458,446 requirement. The worker's collectors are still active. Neither Linux nor Windows has submitted the browser gate.

A follow-up read of all 18 fleet origin records found only one Linux worker and one Windows worker, with neither ready. Linux published a fresh tools-stage record with 194,481 free inodes against 458,446 required. Windows attempt 200 still showed its older source-capture activity, with no newer readiness record. The current native preflight and browser waiters remain the owners for both platforms.
