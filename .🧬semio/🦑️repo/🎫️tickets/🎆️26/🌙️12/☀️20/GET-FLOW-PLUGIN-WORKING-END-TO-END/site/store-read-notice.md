# Fleet store notice

The repository dev router called a missing notice owner before it could show help. The local store reader already had a timestamp marker and a declared 60-second retry window. Restored a read-only notice that uses this marker and the existing language protocol. Missing, invalid, expired or future markers leave the command quiet. The notice reads no shared volume and does not change remote admission.

- The neutral fixture reproduced the absent module in 20261227T040205095Z-12830-4jtovt. The final implementation passed seven cases and 17 assertions in 20261227T040341924Z-15964-ma2f9b, including the explicit command language over the environment.
- An independent SQLite implementation matched all seven fixture cases in 20261227T040341898Z-15966-kbei12.
- The actual repo dev playground help returned exit zero with its English notice after passing --language=en. This checks command loading only. No browser build or dev session is established by help.

## Fleet owner reconciliation

The fleet-authored owner was recovered by bounded read from m08. m08, m20 and the server agreed on SHA-256 `9ebe49e495dad571d140cfbc1fc0d6cf2a1a0959e6dbc43c240c20aaa510cddf`. Its texts companion arrived locally and matched receipt `8e6346934e9e3e6be5b7a525a93ea74bdbd72b02a59e4579143474a440a59876`. The current implementation now reads this checkout's local machine registration and probes its configured shared store through the existing bounded reader. It returns a boolean identifying whether the notice was emitted. It preserves the authored 700 ms deadline and 60 second hold, and retains the command language flag over the environment.

The previous local-only marker implementation failed the newly authored nine-case behavioral fixture (20261227T044317660Z-22903-ho2i6t). The corrected code passed nine Bun cases and 41 assertions (20261227T044514009Z-27642-075kui). An independent SQLite implementation matched all nine fixture outcomes (20261227T044347873Z-24270-tloeiv). A separate isolated actual-reader check verified a missing store file responds without a notice in 18 ms (20261227T044508455Z-27383-kkimxc). The timed-out-store branch was checked through its injected bounded-reader port; an actual unresponsive network volume was not reproduced.
