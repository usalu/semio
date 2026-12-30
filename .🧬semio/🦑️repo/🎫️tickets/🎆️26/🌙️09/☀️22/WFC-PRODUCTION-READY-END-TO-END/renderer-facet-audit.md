# WFC renderer selection audit

The WFC site declares `engines: [surface, graph]`. Its Vite contribution passes `site.engines` and an empty `browserSessionFactories` array to `createFrameworkOsDevConfig`; the browser entry admits the five WFC variants explicitly. The component-generated `build-bitmap-site` target delegates to the canonical `@semio-tech/framework-os-dev:build-bitmap-react`, which runs the bitmap variant distribution; a separate wrapper is not implied by this path.

The upstream generated build graph computes `distributionEngines` from the contribution’s browser session factories in `🎮️playground-targets/🟨️.mjs`. Current live line 277 supplies `contribution.browserSessionFactories ?? []`, selecting the renderer facet for WFC. An earlier read observed an older live revision without the fallback; the current bytes supersede it. The renderer facet excludes Puzzle but still includes Editor alongside Surface and Graph. The WFC `site.engines` list reaches Vite but is not passed into this upstream task edge calculation, so it cannot prune Editor before scheduling. The reported Puzzle edge may reflect a previously sealed/promoted graph; that relationship needs confirmation from the actual run receipt rather than assuming live source was used.

No graph was launched and no source was changed in this audit.
