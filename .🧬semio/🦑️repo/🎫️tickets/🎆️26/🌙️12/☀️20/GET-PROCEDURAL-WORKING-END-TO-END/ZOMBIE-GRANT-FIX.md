# Zombie capacity grant repair

The capacity liveness probe now rejects an unreaped Linux zombie or Darwin zombie/exiting process when a recorded birth exists, in both neutral TypeScript and MJS identity implementations. Existing creation-time reuse detection and conservative treatment of missing birth or unreadable state remain. The state interpretation follows the existing unit-cache zombie handling. Windows keeps its prior behavior.

The new language-neutral cases exercise same-birth zombie, Darwin exiting, live, unknown, reused PID and Windows observations against both implementations. A real macOS child held unreaped by a Python parent was independently identified using ps and then rejected by both implementations and the capacity gate probe; this test failed before the repair. Focused existing identity and new tests passed: 15 tests, 101 assertions. Linux behavior was exercised using the same fixture but not a live Linux process in this run.

Files: 🧰️framework/🔨️modules/🏃️process/🔖️identity/🟦️.ts, 🧰️framework/🔨️modules/🏃️process/🔖️identity/🟨️.mjs, and 🧰️framework/🔨️modules/🏃️process/🔖️identity/🧪️tests/🧟️zombie-grant/{🟦️.ts,cases.json}. This checks the gate liveness probe; no graph launcher, live grant files, or scheduler process was modified.

## Performance correction

Normal capacity liveness now takes a single combined birth/state observation and caches the live result for two seconds. Darwin Bun obtains it from libproc (status 5 and status 0 with PROC_FLAG_INEXIT); the POSIX fallback requests stat and lstart together. This avoids launching ps on each cache hit. The new cache tests cover expiry in both twins. Zombie transitions can be observed up to two seconds later. The complete focused suite passed 17 tests and 111 assertions; an independent Node run also exercised POSIX fallback live and reused-PID verdicts.
