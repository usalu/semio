# Paint test strict typing

The fill fixture assertions accept unknown actual values for comparison with JSON fixtures. Gradient-only paths narrow paint variants explicitly; SVG reference helpers reject unsupported pattern or conic paint instead of assuming radial geometry. The owned scene projection preserves conic and pattern fields. The existing independent SVG, Immer, Vector4, SQLite, and canvas comparisons remain in place.

The registered `repo tools exec --light tsc` strict check passed for all four affected files. The registered Bun test run passed 71 tests across those files with 2,160,261 assertions. The repository test-file/typecheck combined request did not complete and was cancelled; the explicit registered tool runs provided the results above.
