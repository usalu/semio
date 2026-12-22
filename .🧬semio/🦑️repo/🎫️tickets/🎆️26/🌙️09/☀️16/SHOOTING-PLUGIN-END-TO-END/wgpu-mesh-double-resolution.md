# WGPU mesh delivery resolution

The WGPU icon renderer already converts authored mesh identities to catalog delivery paths. The frame worker applied the identity resolver again, which rejected the catalog delivery path and stopped the asset stream. The worker now accepts an exact catalog delivery path or resolves an authored identity, rejecting unknown and ambiguous mesh paths.

The language-neutral fixture is checked against the real catalog with Ajv and an independent SQLite lookup. The focused Bun test passed with 109 assertions, including every catalog delivery path and malformed or unregistered paths. The first-party frame-worker generator and its projection and carrier-census check both passed. Browser verification remains with the active end-to-end run.
