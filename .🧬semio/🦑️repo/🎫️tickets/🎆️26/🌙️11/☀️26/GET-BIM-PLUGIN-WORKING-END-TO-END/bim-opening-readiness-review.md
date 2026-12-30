# Opening readiness measurement

The editor speed probe waits for each plan or world surface to show a nonblank, completed frame. Its timeout was compared directly to navigation-relative performance time. A surface checked after the page had been open for the timeout duration was therefore reported as missing immediately, even if it appeared on the next frame. The regression test reproduced null instead of 100010 ms.

Each invocation now computes its deadline from its own start and only accepts a frame before that deadline. Successful results retain the existing navigation-relative timestamp required by the opening report. Four language-neutral vectors cover a long-lived page, missing readiness, the deadline boundary and a new page. An independent SQLite query validated their expected values. The speed and acceptance-gap suites passed 38 tests.

This tests the serialized probe with a deterministic fake rendering environment, not real startup or a release candidate. An indefinitely suspended requestAnimationFrame can still delay completion beyond the deadline; the change does not add a wall-clock watchdog. No product, staged source, or Pages files were touched.
