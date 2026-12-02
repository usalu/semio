# Connected PDF Hub Handoff

Run the isolated, scoped development owner from the workspace root:

```sh
repo run os-hub:local-hub-owner -- --packages stdio,stdio-pdf,gis,space
```

An optional loopback URL precedes `--packages`. The package flag selects a private built Hub host. The owner publishes the materialized catalog and retains the host until it exits; its readiness message exposes the URL and admin capability path, not the executable and catalog paths.

For the connected PDF runner, use a repo-routed ticket owner and keep the work inside the retained callbacks:

1. Acquire `withBuiltLocalHubHostV1(invocation, phase, ...)`.
2. Within it, call `withMaterializedTrustedCatalogBundleV1(host, context.control, trustedBootstrapSelectPackages("stdio,stdio-pdf,gis,space"), ...)`.
3. Call `validateAndPublishTrustedStdioGisCandidate(host, actualPhase, receipt)`, then acquire `withLocalHubHostTaskV1(host, actualPhase, ...)`.
4. Run and await `run-connected-pdf-native.ts` within that task, passing `PDF_CONNECTED_HUB_BIN=context.binaryPath` and `PDF_CONNECTED_CATALOG_ROOT=context.dataRoot` along with the owned environment and control. The runner seeds `trusted-catalog/current.json` and its named generation into its own data root.

The executable is bound to the completed producer receipt by `withBuiltLocalHubHostV1`; the private data root and executable are valid under the retained owner lifetime. Do not infer either from cache paths or scrape the running process.

Sources: `🌎️hub/🚀️local-bootstrap/👷️dev-owner/🟦️.ts`, `🌎️hub/🚀️local-bootstrap/🏃️execution/🟦️.ts`, `🌎️hub/🤝️integration-harness/🟦️.ts`, and this ticket’s `run-connected-pdf-native.ts`.
