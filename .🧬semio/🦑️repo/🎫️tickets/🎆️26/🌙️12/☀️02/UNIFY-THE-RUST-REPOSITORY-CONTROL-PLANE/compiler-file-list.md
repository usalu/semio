
# Frozen compiler inputs

The compiler file-list parser now records physical absolute source paths that contain spaces or Unicode. A fixture uses TypeScript 5.9.3 to resolve an imported file and verifies that the frozen run records both files, while preserving compiler diagnostics. The original suite returned 31 passes and one failure after the path correction. The remaining failure identified two missing service-key declarations. Both declarations now match their implementations. The two focused regressions passed in one run. The host interrupted a full rerun during its ambient-program test.

The complete compiler suite subsequently ran through machine capacity admission and passed all 32 tests with 346 assertions.
