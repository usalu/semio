# Shell Refresh Repair

The refresh caller referenced missing window-head helpers while shell state and rendering still use BuiltNode values. Window publication now preserves pending bodies and structurally identical records using that state contract. Existing window-body tests cover additions, removals, activity, stable records and store subscriber notifications; the focused combined run passed 3 tests and 18 assertions.

The initialized tree scheduler lacked the stamp and coverage methods called by refresh. Per-body versions now permit coverage only of unchanged, non-deferred, non-in-flight pending work; reset advances the version. The refresh records coverage only after a successful guest response. The ticket coverage test passed 3 tests and 6 assertions, including deferred work and reset. The preexisting scheduler suite passed 17 non-DOM cases under Bun; its four DOM cases need the browser test environment.
