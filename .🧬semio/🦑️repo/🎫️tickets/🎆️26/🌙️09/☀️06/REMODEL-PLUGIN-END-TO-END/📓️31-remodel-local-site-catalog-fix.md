# Remodel local-site release catalog

## Route and defect

The canonical `LocalSiteBuildScript` holds the selected session with `withLocalSiteSessionV1`, checks its generated session source against the projected `🔌️plugins.json` and `🎠️playgrounds.json`, and supplies the exact catalog root to the Vite release configuration. Remodel's contribution selects its `📦️release.ts`, which delegates through `🧩️common.ts` to the shared release builder. Before this change the builder used the staged session alias but resolved the playground and production component inventory from the ambient generated registry; its browser entry also imported the ambient catalog. The two inputs could therefore disagree with the held projection.

The Remodel config now supplies the existing `readSessionCatalogProjectionV1` and `catalogBuildInventoryV1` interfaces and a browser catalog module using `preparedLocalSiteCatalogV1`. The release builder opts into those interfaces for this contribution: its selected inventory and browser catalog, session, plugin and playground aliases all use the same managed local-site root. It refuses an incomplete opt-in, a different managed root and a staged inventory larger than the selected session. Other contributions without the opt-in retain their previous release behavior.

## Verification

* `🧪️remodel-local-site.test.ts`: 3 passed, 22 assertions. Executes the actual Remodel release config against a fixture publication, stubbing artifact delivery, engine deliveries, cache and product paths; independently checks inventory with SQLite and the browser import closure with esbuild. Includes extra inventory, wrong root, missing staged rows, incomplete opt-in and ordinary non-opted behavior.
* Remodel `dev-route`: 5 passed, including the language-neutral `🧫️local-site.json`, actual session producer and Graphlib closure oracle.
* Existing release-scope contract: 7 passed. Shared release-builder tests: 3 passed. `repo limits` on the four changed source/test files: passed.

The earlier regression test failed before the repair because `localInventory` was absent. No release build, staged component verification, deployed browser, or end-to-end boot was run. Product boot metadata remains separately owned. The parent ticket stays open.
