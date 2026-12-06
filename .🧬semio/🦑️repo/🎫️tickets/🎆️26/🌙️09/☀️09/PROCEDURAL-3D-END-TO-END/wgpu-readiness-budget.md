# WGPU Readiness Budget

Mounted acceptance accepts an optional `--wgpu-build-seconds=<seconds>` between 1 and 86400. Only the WGPU owned-listener readiness loop uses this separate budget. After readiness, the existing positional seconds value starts the renderer witness and browser acceptance budget. Without the option, React and WGPU retain the existing shared phase deadline. The source-cut, listener ancestry, acceptance gates, cancellation, failure cleanup and successful `--keep-serving` ownership remain in place.

This option does not extend an enclosing repository command’s own issued deadline; a future launch must have sufficient outer lifetime. It does not change an already running launcher.

The language-neutral `wgpu-readiness-budget.json` cases are checked with an independent SQLite oracle. The focused mounted policy suite passed 9 tests and 70 assertions; the TypeScript launcher passed Bun transpiler syntax validation. No listener or build was started.
