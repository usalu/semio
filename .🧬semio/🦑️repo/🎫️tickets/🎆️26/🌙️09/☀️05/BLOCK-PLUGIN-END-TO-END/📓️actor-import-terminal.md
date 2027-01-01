# Actor import terminal and cancellation ordering

The browser import now registers its exact operation terminal observer before sending Cancel for a task aborted during admission. This preserves a terminal delivered synchronously by the transport. An owner that has already retired cannot register a terminal. The receiver rechecks the owner when success or refusal arrives and before the Shell interprets a typed refusal, so a late reply cannot confirm an import or authorize refused-catalog cleanup in the replacement owner.

A synchronous cancellation dispatch exception or an asynchronous rejected dispatch reports uncertainty once while preserving the original terminal subscription and mutation ordering. No retry or success is inferred from dispatch failure. The existing waiting and cancellation advisory remains separate from an exact terminal. These changes do not abandon the retained import lane merely because a timer fired.

Five focused tests failed before the change in 20270101T143626115Z-82671-5kq55w. The combined React terminal and document-load suites then passed 85 tests in 20270101T143707743Z-85798-89bxub. The extended coverage adds an asynchronous send rejection and a direct-actor test that pauses admission, cancels, synchronously delivers the exact terminal from the cancel handler, and proves the next import remains ordered. The first run of the extended test observed the expected cancellation notice, but its test assertion still expected no notice; that assertion was corrected.

World3D also now passes its actual local geometry epoch to its mounted instance layer, matching the render surface and visual stamping. The revision wiring and Three draw checks passed 5 tests in 20270101T143603945Z-81106-onv0m5. The broader browser media and draw suite passed 132 tests in 20270101T143833749Z-91807-azz9wi. The local geometry epoch is independent of the full actor artifact revision, so these checks do not prove the visual transition from preview to committed geometry.

The live Pages release watcher remained below its 1,792 MiB headroom threshold. The latest observed headroom at the time of this check was -2,309 MiB, and no new build was promoted.

The corrected final combined React run passed all 87 cases in 20270101T143902205Z-93808-cvepaf, including the direct-actor synchronous cancel acknowledgement, both cancel-dispatch failure modes, and the previous retained catalog custody cases.
