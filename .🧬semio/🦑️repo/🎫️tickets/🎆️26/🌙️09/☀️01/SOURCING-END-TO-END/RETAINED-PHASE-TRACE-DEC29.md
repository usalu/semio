# Retained command diagnostics

The retained command driver no longer writes sampled diagnostic lines to host stderr. With runtime diagnostics enabled, its existing power-of-two sampling now records the current lifecycle phase, original operation and generation in the framework's bounded trace-event ring, using the step's last observed clock. If no clock reading is available, the trace owner records an omitted event. This uses the established nonblocking trace interface and does not format or allocate the former stderr line. The former line's detailed grant and publication fields are not present in the trace event schema.

A neutral phase-label fixture passed an independent lodash check. A Rust law checks the helper's phase, operation, generation and timestamp against that fixture; it is authored but not compiled or run. `repo test-file --dry-run` selects `semio-plugin-retained-command`, and targeted `repo limits` now passes. No separate native job was started.
