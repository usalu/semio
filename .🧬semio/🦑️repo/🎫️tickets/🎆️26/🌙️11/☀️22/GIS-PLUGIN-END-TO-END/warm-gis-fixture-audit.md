# Warm GIS Fixture Audit

The `dev/🌱️birth/🧪️tests/🟦️.ts` test “graph-free playground stages exactly the missing components needed to boot” consumes `🧫️fixtures/playground-staging.json`. Its warm GIS row supplies descriptor, bridge and marker facts but omits `sourceVerdict`, while expecting no build. The current `preparedComponentVerdict` treats the omission as `unattested` with `receipt-missing`, so GIS correctly appears in the selected build set. The test's SQLite oracle likewise checks only the older four physical facts.

Production `stagedComponentFacts` reads the component source receipt and compares it to the selected source tree. A complete module with a current source verdict is prepared and skipped; a stale or unattested module is selected for rebuilding under the default policy. Thus this assertion demonstrates stale synthetic fixture and oracle evidence, not by itself a runtime warm GIS regression. A current on-disk GIS verdict still needs its own readiness check. No source or tests were changed in this audit.

The fixture now gives warm GIS a current source verdict, explicitly covers missing receipt and stale GIS, and keeps the existing unattested host selected. The independent SQLite oracle requires current source attestation. Focused `repo test-file` passed: 16 tests, 339 assertions, 0 failures; the runner confirmed its test file was unchanged on the live tree.
