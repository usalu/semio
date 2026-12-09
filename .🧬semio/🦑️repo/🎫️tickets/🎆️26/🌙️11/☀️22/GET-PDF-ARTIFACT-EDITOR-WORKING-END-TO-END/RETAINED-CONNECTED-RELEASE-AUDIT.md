# Retained Connected Release Audit

There is no established supported command for the standard connected journey using only a complete existing trusted retained Hub, MCP, catalog and R78 browser binding, without a new build or materialization.

The existing `connected-activation-root` resolves to `s-local-iUNubM`. A read-only current `productFingerprint` comparison found that its PDF module equals the retained `r78-proof/verified-components.json` (run `20261209T155459330Z-11348-xzzy4u`). This proves that browser product equality only; it does not establish a matching release source cut or catalog.

Release publication directories do physically contain some older `os-hub` and `semio-os-mcp` executables and `.semio-artifact.json` owner/file markers. Those markers alone do not prove the completed compiler output and retained source binding required by the standard owner. The publication paths derived for the current live Hub and MCP manifests have neither marker nor executable (read-only probe `20261209T155519533Z-11619-53sea5`). The R78 connected script's recorded retained source root `/Users/ueli/.lv/o/3f08/c/b1e6f0ebec9a` is absent, so its original snapshot path cannot currently be reacquired.

`connected-pdf-owner.ts` always invokes the managed MCP artifact producer and `withBuiltLocalHubHostV1`, which binds an actual completed captured compiler observation to the published executable. It then invokes `withMaterializedTrustedCatalogBundleV1` in its owned Hub data root and validates/publishes the candidate; that path captures actual compiler observations and catalog producer claims. Existing `withPublishedLocalHubHostV1` is an API for a different composition and the standard connected entry does not expose a retained-catalog-only route. Neither old logs nor a browser activation receipt establish a live, compatible authenticated catalog and executable custody.

No build, installation, host or browser was started, and no executable or admission check was altered in this audit.
