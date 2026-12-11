# Graph Client Checkout Identity

The captured playground child ran a graph client with a live working directory while its graph host launcher used the overlay checkout as its working directory. Endpoint identity includes the checkout root. The client implicitly used its own working directory, whereas the started service published the overlay identity. It therefore waited on a different socket despite the service reporting ready.

The invocation root is now passed explicitly through host connection, moved-implementation candidates, host status and hold, consent-denial diagnostics, restart ownership and retirement. The host command, read-only status, foreground listener, reload status and Nx host hold use the same explicit root. `requestPlanV1` keeps the original invocation root for host identity and separately uses the existing `snapshotPlanRootsV1` result for the workspace and snapshot carried in the graph request. The endpoint contract still hashes and checks implementation, canonical checkout and machine-state root, so a client does not attach across checkouts.

Changed files under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`:

- `🏗️build/🏡️resident/🚪️client/🛰️plan/🟨️.mjs` and `🟨️.d.mts`
- `🏗️build/🧭️invocation/🛰️plan/🟦️.ts`
- `🏗️build/🏡️resident/⌨️command/🌐️host/🟨️.mjs`
- `🏗️build/🏡️resident/⌨️command/🌐️host/🔭️status/🟨️.mjs`
- `🏗️build/🏡️resident/🏗️composition/🌐️host/🟨️.mjs` and `🟨️.d.mts`
- `🏗️build/⌨️command/🌐️host/🟦️.ts`
- `⚡️caching/🚀️bootstrap/📜️script.ts`
- `🏗️build/🏡️resident/🧪️tests/🚪️client/workspace-root.json` and `workspace-root.test.ts`

The neutral fixture starts two real local socket services with distinct checkout roots while the caller remains in the first. It checks connect, status and hold target the requested root and use distinct tags; SQLite independently judges the expected root and Ajv validates the fixture. The bounded `repo tools exec --light bun -- test` run passed this regression and the existing status-deadline suite: 9 tests, 35 assertions. No heavy build or real captured-source launch was run by this work. The old retained cut contains the previous client code: it cannot exercise this source fix without a supported new code capture, and its captured files were not edited.
