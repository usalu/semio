# Native browser-site runner audit

The dev router imports the absent browser-site runner and calls `runNativeBrowserSiteV1(implementationRoot, repoRoot, invocation)`. No exact runner was found in the direct retained checkout cuts under /Users/ueli/.l/3f08/c.

The selection owner admits a release variant and optional repository compiler placement, but calls browserDescribeArgumentsV1 without its required build mode and forwards the placement flag into component IDs. That validation seam needs correction.

Existing owner interfaces: browser-describe invokes ComponentsScript with the caller authority and a browser facet; playground stage handlers publish catalog, session, and browser support using ensurePlaygroundCatalogV1(workspace, invocation), ensurePlaygroundSessionV1(workspace, invocation, variant, profile), and ensureBrowserSupport(workspace, invocation, profile). BrowserToolsScript.run(args, collector?) admits registered engines, prepares tooling, runs each registered producer and then fonts; runNativeBrowserToolPublicationV1 passes publication proof to the invocation-bound collector. publishBrowserAssetsV1(workspace, invocation, [profile], callback) publishes generated assets then Canvas.

OS distribution LocalSiteBuildScript.readNativeInputsV1(args) reads the held session; runWithNativeGenerationsV1(args, generations, support, pinned?) requires distinct invocation-bound collectors and support coverage before buildDistributionV1. The generation collector owner was absent during this check and is in active development. Exact overall wiring and publication timing remain to be established by the runner owner; no build was run.

## Integration preflight

The later live check examined 12 production files in site-task, flow-task, static-task, native collector and distribution: all 176 literal relative import paths resolved. The site-to-flow and site-to-static receipt calls and distribution collector calls matched their current exported parameter lists. No further concrete mismatch was found. This bounded source check does not establish full TypeScript or runtime correctness; the in-flight runner was excluded. Receipt: 20261228T102457984Z-11100-hiaqd5.
