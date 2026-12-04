# Graph Service Tee Export

The current run-record tee module exports `copyOwnedRunOutputV1`, and the output module imports that symbol directly. Both modules imported successfully together under the repository-pinned Bun. The focused tee suite passed all four tests, including the direct owned-output case.

The launchd-owned graph service reports running with one workspace, PID 19409 and code identity 7558825aeffb. This is a status observation and does not prove a fresh restart or descriptor iteration succeeds. No service restart or source change was made.
