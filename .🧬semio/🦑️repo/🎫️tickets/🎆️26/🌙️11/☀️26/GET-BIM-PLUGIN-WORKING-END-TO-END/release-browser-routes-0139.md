# Compact release browser routes — 01:39 UTC

The compact finisher moves `🔌️plugin-modules` into a 16-hex immutable tree (`site/release.mjs:51–70`), and the compact host serves only candidate-declared logical paths. Before this fix, the smoke's full-editor branch asked for `/semio-site.json`, constructed unversioned module core URLs, and matched a shard suffix containing `/🔌️plugin-modules/`; a correctly hashed tree cannot match that shard suffix. Replay-only receipt and bridge probes also used unversioned paths. The separate verifier had the same `/semio-site.json` assumption; its owner has repaired it with an explicitly pinned compact mode. The packaged native `.semio-site.json` receipt is a different file and must not be substituted as a split manifest.

`bim-browser-smoke.ts` now derives exact decoded manifest, bridge, shard, descriptor and receipt paths from the runner-verified module route via ticket helper `bim-browser-routes.mjs`. It requires actual browser response map entries for the exact manifest, bridge, each chosen core network path and same-tree shard, all HTTP 200; an old/unversioned or wrong tree no longer counts. It reads the same-tree transpile receipt, requires its raw component hash to match the supplied component, selects all declared safe unique core paths, and obtains core network paths using the shared `readStaticCoreManifestV1(...,{compact})` contract. Normal unversioned playground remains supported. Optional replay uses the same verified receipt and bridge route. This provides resource provenance/observation checks, not a proof of visual output.

Test-first receipts: missing route helper `20261230T013716035Z-14955-mj9t9i` and missing transpile parser `20261230T013817674Z-22283-i1mppx`; targeted route suite passed 4 tests/17 assertions including independent SQLite route vectors `20261230T013913161Z-28725-j54xt0`. Integrated routes, static-core and runner suites passed 44 tests `20261230T013843475Z-25409-rrslaj`. Actual candidate packaging/browser acceptance was not run. Earlier local inspection found no `semio-site.json` under current prototype/release build folders (`20261230T013635535Z-10554-l3fv7s`), but those are not the future held release bundle.

Files at completion:
- `bim-browser-smoke.ts`: `87b7a52a527600187bd1a30aafa799485251027e3047e512fd2d938656a3c95c`
- `bim-browser-routes.mjs`: `6acc845f9755e67a6c58eba2cabb4f7a17dd07b4945360b868b1c21a292e9ab9`
- `bim-browser-routes.test.ts`: `7e9bfb9917f466c83ee15826bc0a4f133c42a78f428771afa51a8193cd305993`
- `bim-browser-routes.vectors.json`: `f75abf42de232344508e4d1c5f333d742f9bc3173aace07fb42b01d3dcbc919c`

No product source, stage, running queue, browser, Pages or build changed.
