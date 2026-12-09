# Actor Runtime Boundary

The authenticated CAD test enters `withPublishedIsolatedTrustedCatalogV1`, which calls the non-retained `withMaterializedTrustedCatalogBundleV1`. Its document-opening package calls `buildClosedBrowserActorArtifactV1` in the Vitest Node worker. `🌐️browser-bundle/📜️script.ts:440-441` requires the parent runtime version to be Bun 1.4.2; its policy and child assertion also derive runtime identity from the parent, and codegen fingerprints and launches `process.execPath`.

The actor has no direct `Bun.*` call, but its source capture calls `bundleVirtualJavaScript`. The non-captured path of `⚡️caching/📦️bundle/🟦️.ts:107` launches its Bun-only worker using `process.execPath`. Correcting actor codegen therefore also requires the shared worker owner. The selected registered Bun, its version, executable fingerprint, child assertions, policy and producer verification must all refer to the same executable under the existing issued control; a change to the launch path alone does not establish that binding.

`📸️retained-actor/🟦️.ts:29` also launches a Bun captured-source loader using `process.execPath`; the isolated CAD route uses the non-retained strategy, so that occurrence was not established as reachable in this test.

No correction or red/green test was completed. The existing actor producer verification and shared Bun worker require a cross-runtime owned invocation test before this change can be made safely; the earlier exploratory import edit was reverted.
