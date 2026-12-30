# Thermal environment startup boundary

The environment settings module formerly reached the semantic catalog validator merely to resolve a reference preset. Resolution now lives in a type-only-dependent thermal reference leaf and is called directly by the settings, CLI, batch and preview paths; the public package re-exports the same function. The catalog validator's own checks remain unchanged. The separate thermal timeline evaluator remains in its original module.

An independent esbuild production bundle of the settings module includes neither catalog semantic validation nor catalog volume rules. The pre-change boundary test failed and now passes. Three existing differential scenarios verified catalog validation, explicit/authored/inline/absent precedence and unknown-preset errors against their independent catalog JSON oracle. Five focused boundary and reference tests, four drawing-transport tests and the full React typecheck passed.

The repository feature runner could not promote its implementation because the live capacity ledger uses format 11 and the executable reads format 10 (blocker g1-m03-473); the existing differential scenario handlers ran through the authorized native fallback.
