# Owned Input Export Check

The live owned-execution TypeScript entry point re-exports `finishOwnedCommandChannelInputV1` from the capture module, which defines it. A named import through `repo tools exec --light bun` succeeded and returned a function. No source changes were needed.
