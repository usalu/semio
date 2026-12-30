# Linear idle preview harness repair

The focused harness was stale after linear placement/result types and result validation moved into the snapshot module. Its test snapshot now declares the current value shapes and includes the real snapshot result validation functions; the real inference, engine and report functions remain under test.

The repo light-tool run passed the existing idle boundary CSV cases and SQLite oracle, the report fixture, and partial, duplicate, stale-geometry, pinned-distance and spacing rejections. The compiler emitted one unused-function warning. The harness stubs other snapshot types and does not replace a native build. No product files changed.
