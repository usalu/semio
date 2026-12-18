# Held-Back Promotion Diagnostics

Promotion called heldBackDiagnosticLinesV1 without a definition or import. The helper is now owned and exported by promotion, formats bounded row paths and messages with the declared localized blocked-row and blocked-more policy, and is used for both held capture syntax rows and the actual validation rows that caused a last-proven fallback. Normal source locations are retained, and diagnostic output does not change validation or pointer handling.

The language-neutral diagnostic vectors and independent SQLite formatting oracle passed with 11 tests and 20 assertions, including German overflow and bounded single-line output. The focused real store cases now pass for syntax hold-back, missing export location and expired capture. A fourth, independent retry case remains failing: generation receipt uses an intentionally stale stamp and a load touches the same bytes, leading to 12 captures instead of one. Its retry/tree semantics were not modified under this task's promotion helper scope.

## Failed-candidate retry custody

Before a candidate can be held back and loaded, the promotion now captures stable actual live hashes for held or intentionally stale source paths, leaving the receipt tree and its stale markers intact. The failed candidate is compared with this separate observation using forced rehashing; a timestamp-only change with identical bytes no longer causes repeated capture, while materially different live bytes trigger a retry. Unreadable or unstable required observations fail closed, and cancellation is checked for each file.

The focused store suite passed six tests and 25 assertions, including language-neutral timestamp-only and material-edit vectors checked by SQLite and the prior 12-capture regression. The other agent's broad store suite passed 35/35 before the test-only vectors were added; a latest-source rerun was requested.

The other agent reran latest-source checks: the full store suite passed 36/36, partition promotion 2/2 and partition fallback 6/6. The focused last-proven suite passed 11/11.
