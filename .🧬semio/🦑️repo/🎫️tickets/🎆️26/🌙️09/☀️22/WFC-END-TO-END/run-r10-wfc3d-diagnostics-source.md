# WFC3D Diagnostics Source Check

Native run `20261220T182229213Z-11365-07zsxd` failed with E0599 in `semio-plugin-instance-app`: `OriginalToolRunNativeState::diagnostic_frontier` and `ToolRunTraceStore::diagnostic_compaction` were unavailable in that run's inputs.

Current live sources already define both methods publicly and without conditional compilation: the former in `🔌️plugin/⏯️tool-run/🎞️tick/🛬️native/🦀️.rs`, the latter in `🧰️framework/🔨️modules/⏯️tool-run/🗄️trace-store/🎟️funded/🦀️.rs`, unconditionally mounted by the trace-store root. This is a structural source observation; no current native compile was run. The old run began at 18:22 UTC and cannot establish current compiled behavior. No code was changed.
