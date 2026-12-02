# Explicit Capacity Scheduler Forecast

`runSingleFlightCommandV1` calls `runScheduledInvocationV1`, which classified every command except `inputs` as `phase:compile`. The compile class reads shared learned history independently of the single-flight key, explaining the same 7263 MB forecast for different capacity commands. The later host gate interprets `--memory` as a retained reservation minimum; it does not impose a hard memory cap.

Plain `repo capacity run --memory=<MB>` now uses that declared reservation as its scheduler forecast, with a separate `capacity:explicit` estimate class. The host gate, all non-explicit commands, and `--unit` requests (whose unit-derived reservation may exceed `--memory`) retain their previous adaptive behavior. A scheduler wrapper can also supply a forecast for a fresh invocation against an already frozen snapshot; it cannot change the forecast of a queued request in place.

The language-neutral fixture covers explicit 768 MB and 1536 MB, arguments after `--`, invalid memory, other commands and unit-sized requests. SQLite independently selects the explicit forecast or the learned fallback. The regression failed before implementation and passes afterward: 1 test, 12 assertions. The existing scheduler suite passed 34 tests, 297 assertions using `repo tools exec --light bun -- test`. No queued work, daemon or host grant was changed.
