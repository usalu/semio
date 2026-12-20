# Retained Overlay Control

The prepared playground caller already has an issued control, but did not pass it to the retained overlay. The retained overlay now checks that supplied control belongs to the exact invocation and creates a requested descendant, preserving its cancellation and deadline. The cold browser successor has no supplied ancestor and retains invocation-level control. Fresh source-cut behavior is unchanged.

The retained-control and retained-overlay tests passed: 3 tests, 51 assertions, including forged parent rejection. The broader prepared playground fixture had 11 passing cases, including Draw, and two unrelated failures in untouched fresh-cut branches: CAD expects renderer-build before emitter but actual order is emitter then renderer-build; scoped S/XLSX expects `{s-boot}` but actual selection is `{s-host, stdio-office}`. No CAD or S behavior was changed.

The two stale fresh-route fixture expectations were corrected without production edits. CAD now expects the emitter before renderer; S/XLSX models its authored renderer route, scoped boot selection and deferred renderer. The complete prepared and retained overlay/control tests passed: 14 tests and 535 assertions.
