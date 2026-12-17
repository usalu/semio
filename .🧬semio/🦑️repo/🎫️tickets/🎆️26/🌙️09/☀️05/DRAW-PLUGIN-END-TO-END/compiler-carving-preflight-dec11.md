# Compiler Carving Preflight

The Draw component log reported the `semio_draw_member_decode` Wasm library at 1,847 MB against the 1,536 MB class budget, then continued to 855 compiled and 1,083 reused units. This line alone is not a failure. The ceiling schema sets enforcement to `report`, and `native-build/🧩️component-pass/🟦️.ts:636` records the alarm as a failure only in `fail` mode. The schema describes the carving list as closed and only shrinking; a new exception is not justified by this report. The repository limits and land gate can independently refuse a newly over-budget unit.

Continuing the active run is the only verified fast path. An identical later retry can reuse shared Cargo/unit-cache artifacts but retained hit counts are not guaranteed: the log reports an 88% image watermark and background collection. No rerun or cache clearing was performed.
