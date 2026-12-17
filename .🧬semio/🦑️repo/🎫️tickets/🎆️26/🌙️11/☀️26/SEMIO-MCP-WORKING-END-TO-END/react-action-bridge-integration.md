# React Action Bridge Integration

`action-bridge-live.test.ts` connects the MCP SDK to the native stdio gateway and React WebSocket bridge. It loads the real Note manifest and native capability catalog, routes a controlled spawned Note app through `createAgentArtifactRouteV1`, prepares and invokes `setGridVisible`, and checks the auxiliary window provenance, unchanged focused host window, and returned guest output. Its temporary workspace is isolated under `🗑️generated`.

The initial `coverage-native-target` binary rejects target-only window requests with `INPUT_INVALID: target windowId requires the identical explicit caller context`. The test retains the target-only success assertion. With `SEMIO_PROBE_CONTEXT=1`, supplying the matching caller context, the entire connected path passes. This tests a controlled host callback, not a mounted Note renderer or actual guest mutation. A newer gateway build is required to validate target-only behavior.
