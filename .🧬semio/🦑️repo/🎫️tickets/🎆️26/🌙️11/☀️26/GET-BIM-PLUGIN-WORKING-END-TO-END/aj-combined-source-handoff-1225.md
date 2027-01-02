# Combined source handoff

The isolated bim-combined-source-handoff.ts validates the pinned r09 selection, native resolver, reviewed 144-path schedule plan and all source objects through inspectLturnRoutePlanV1, then revalidates the frozen ancestry through runBimSourceHandoffV1. It requires the caller-provided exact nonempty published preview SHA-256, five existing prior layers, and restricts execution to the exact combined overlay and tooling source layers with pinned parent and review arguments. Existing outputs are rechecked on resume.

The standalone API acquires the IFC watch lease and then the continuation lease. The explicit WithWatchLease API is for an outer owner that already holds the former and acquires the latter; that ownership is a caller contract. Both leave active launchers untouched. CLI execution was not started.

Test-first run 20270101T122408148Z-41655-bf0o02 failed for missing implementation. Run 20270101T122512675Z-42680-bdr20c passed five tests and 37 assertions: lease order and borrowed-watch mode, exact two isolated outputs and retry, missing/stale preview and prior inputs, changed review, aborted signal, orphan and wrong-parent output, and cancellation between layers. Source layer executions are synthetic; no candidate source handoff or build was run. SQLite independently checks the two-output count.
