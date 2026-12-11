# Grouped Full-Cohort Browser Gate

The grouped runner accepts `full` with no route IDs to start one signed full-cohort server and execute the three existing five-route batches. Each batch gets up to three attempts. A successful attempt requires process exit zero and exactly one named pass for every selected route, with the exact EN 1992 remedy pass when applicable. Skipped, duplicate, unexpected, missing and failed named results fail the attempt. Browser output and batch verdicts remain visible, and cleanup errors fail the full gate. Explicit route selections retain scoped behavior.

Use the existing retained capacity wrapper with `repo "$T/run-grouped-norm-replay.ts" <signed-snapshot> full <port>`. Full mode has an 18-hour bound: the browser's 16 route/remedy tests each allow 20 minutes, and three attempts can consume 16 hours before staging and overhead. Scoped mode keeps its six-hour bound.

The focused grouped and full-gate test files passed 20 tests and 64 assertions. Fixtures cover named verdicts, a retry, exhausted retries, one server for all batches and a cleanup error. This verifies orchestration with isolated child stubs; it does not constitute a full browser run.
