# Cargo Unit Stage Trace

The authored stage helper existed but the runtime wrapper did not use it. The existing actual-wrapper test failed with child exit 42 because the trace environment variable reached the child (run `20261220T091700674Z-84271-mf8t6n`). Restored opt-in stage emissions and stripped the trace path before cache and compiler processing. The existing suite passes (run `20261220T091823596Z-87765-hy6nm2`: three tests, 24 assertions, including SQLite oracle and real child).

Stages now cover entry, settings, ownership, frame, module remap, arguments, toolchain, manifest, sources, externs, local lookup and restore, cache hit postprocessing, remote miss and claims, compile admission, jobserver and spawn. The helper only appends to an explicitly named existing physical regular file, and otherwise remains silent. Existing pinned and running wrappers do not incorporate this live change.
