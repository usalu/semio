# Prototype Authenticated CAD Hub Gate

Current source admits `HUB_CAD_ROOT_E2E=1 repo run os-hub-ts:two-client-e2e --configuration=prototype -- sqlite '--testNamePattern=authenticated CAD root'`. The two-client runner sets the E2E and SQLite environment; the exact selector activates the extended CAD budget and completion-marker check. This is separate from the live release acceptance target and does not satisfy its release-only gate.

The scenario still calls `withBuiltLocalHubHostV1` with `snapshotSources: true`, then materializes and publishes an isolated trusted CAD catalog. Hub provenance is checked against an actual completed Cargo producer, including live-origin proof; the route does not establish a lightweight reuse of an old binary. No build was started for this audit.
