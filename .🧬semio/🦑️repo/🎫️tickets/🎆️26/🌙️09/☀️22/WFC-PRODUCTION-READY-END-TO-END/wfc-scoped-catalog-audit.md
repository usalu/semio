# WFC scoped catalog investigation

The full S generated TypeScript inventory is emitted by plugin registry `renderCatalogFiles`, using `generatePluginRegistryReport` with stale-channel exclude for generate. Invalid/stale components and withheld dependencies are excluded with diagnostics while source playground entries remain. The global generated file currently observed contains four plugin rows and no WFC; it was empty in the earlier report, showing concurrent catalog regeneration. `composeSpecificOsCatalogV1` imports this inventory; absent its optional session it admits all current generated targets. WFC entry uses that default, so an excluded WFC cannot be recovered by only changing the outer session.

An existing scoped route is `@semio-tech/framework-os-dev:build-local-site-bitmap-react-release`, with dependency `local-site-session-bitmap`. Its producer derives exact variant runtime closure from authored sources, holds each release component model, verifies live compiler-source provenance and semantic descriptor pair and pinned channel, then stages a selected projection transactionally with rechecks. It explicitly requires a live release Original and no S_HUB_URL; a foreign snapshot is rejected in producer.test.ts. Its distribution holds the scoped session and selected browser artifacts while building. This is a legitimate scoped authority but only works when selected WFC release models and browser products are available and current.

As observed, WFC Vite config passes neither `localInventory` nor `localCatalogModule`; live framework Vite config requires both in local-site mode and aliases the catalog module to the latter. The WFC runtime entry currently invokes the globally imported composition without a session. Therefore invoking the existing scoped build alone is insufficient until both build inventory and runtime catalog are wired to the held scoped projection. This is being handled separately. Preserve the full S catalog's semantics and require the selected projection to remain bound to its retained session and artifacts.

A clean graph exposure would add an explicitly scoped WFC site target in `pluginSiteTargetsForCrate` that depends on `@semio-tech/framework-os-dev:build-local-site-bitmap-react-release`, forwards the same contribution and five variants to the site publisher, and selects the local-site Vite artifact owner rather than the ordinary global one. The local distribution owner is `os-dev:local-site:bitmap:react` (SHA-256 prefix ba966650185a55ee); verify the actual artifact layout before consuming. Keep ordinary build-site unchanged. The graph test at `🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/💾️cache/🟦️.ts` invokes pluginSiteTargetsForCrate and checks the existing scoped alpha session/build; extend its language-neutral fixture for dependency, owner and five-variant forwarding. The WFC variant test already checks its covering row.

The scoped build target command shape is `SEMIO_LANGUAGE=en repo run @semio-tech/framework-os-dev:build-local-site-bitmap-react-release --language=en --configuration=release --source=live`; it builds the distribution, not the five-route published site. It is not equivalent to snapshot execution: source is live but selected model and browser artifact reads remain held and rechecked. No build, publication, or proof of successful WFC local wiring was performed in this audit.


## Scoped distribution publication

The repository's public Vite storage resolver returned `.cache/b/p/m/vite/release/ba966650185a55ee/out` for `os-dev:local-site:bitmap:react` on this checkout (run `20261228T023754861Z-54265-x1qu5n`). Resolve it again if the cache layout changes. The path alone does not establish a successful build or receipt.

After the scoped distribution passes its owned build and holds, package all five pages with the ordinary static publisher from the workspace root:

```sh
SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=release repo './🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📜️script.ts' publish \
  --build '.cache/b/p/m/vite/release/ba966650185a55ee/out' \
  --contribution '✏️s/🧑‍💻dev/🎭️variants/🀄️wfc/🧬️schema/🔣️.json' \
  --variants bitmap,grid2d,wfc2d,grid3d,wfc3d \
  --destination '<ticket-generated-candidate>'
```

The target's actual owned configuration and output must agree with this owner. Run the exact-receipt browser matrix before promotion. The enrolled worker `g1-m21` refused the live scoped task at checkout selection, before a build started (run `20261228T023806741Z-54552-686gnt`); the native writer continued.
