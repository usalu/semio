# Captured Command Workspace Projection

runCapturedCommandKernelV1 authenticated and rechecked the captured implementation proof, but passed its root as the command workspace. In the reported execution this was the sealed code lane /Users/ueli/.l/3f08/s/repo-2, whereas the issued Original names /Users/ueli/Documents/semio as its workspace. The downstream owned caller check correctly rejected that lane.

The kernel now retains proof.root for runtime source capture and derives the command workspace from the issued Original via callerRepositoryRootV1. The proof does not grant checkout authority; the existing issued invocation and downstream command selection/checkout checks retain that role. Auxiliary workers remain on their existing path.

The focused entry suite passed 2 tests and 24 assertions, including portable live-versus-code and snapshot workspace cases with a SQLite oracle and rejection of an invented invocation. No native compile, promotion or real dependencies ensure retry was performed. The physical sealed-root integration remains to be verified with a fresh selected implementation.
