# Shared mounted publication review

The `--mounted-all` route retains one `LocalHubHostV1`. Public rotation starts the retained binary with `context.dataRoot`; the later protected `startLocalHub` uses that host's same `scope.facts.dataRoot` and binary. The protected launch reads the no-store module index and asserts its exact generation matches the public verified mounted generation before starting the native group check. It explicitly sets `OS_HUB_STORAGE_BACKEND=fs` and `OS_HUB_DIRECTORY_BACKEND=sqlite` for isolated security smoke; public launch inherits the host environment. This source review did not establish a backend or route conflict.

The native runtime remains within `withNativeRuntimeV1`, and the protected test executable is passed within `withRepositoryCargoTestExecutableV1`'s held callback. No concrete artifact custody mismatch was identified in the inspected paths. Read-only inspection; no managed run or product edits.
