# WFC engine prerequisites

The generated distribution target unconditionally includes Flow and all renderer-facet engines, including Editor, although WFC’s site declares only surface and graph. The node-graph engine remains required because it is statically linked.

A safe narrowing requires one schema-validated effective selection shared by graph generation, artifact readers, and Vite: explicit `SEMIO_SITE_ENGINES`, else the owned site declaration, else existing all-engines behavior. The graph generator must resolve and observe the site descriptor, and its graph selection, owner checkpoint, and graph identity must include the effective override. An action input `{env: ...}` alone does not establish graph invalidation for changed dependencies. Preserve factory-required engines, and align the facet when an explicit override enables Puzzle.

There is already a runtime mismatch: artifact custody gives the environment override priority, while WFC’s Vite configuration passes `site.engines` and the generic Vite config gives that value priority over the environment. Thus an override can request artifacts the bundle omits, or omit an artifact the bundle requires. Fix this parity before pruning prerequisites.

Useful existing test locations: `🚚️distribution/🧩️engines/🧪️tests/🟦️.ts`, engine `🕸️engines/🧪️tests/facet.test.ts`, and graph `🏗️build/🧪️tests/🕸️graph/🛂️admission/🟦️.ts`. Cover absent declarations, WFC default, empty and expanded overrides, invalid names, factory-required engines, and graph memo invalidation when site or override changes. Assert matching producer dependencies, held artifact inputs and Vite omissions.
