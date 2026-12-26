# Raster Wasm source-admission census, 2026-12-26

The repository's `readRustSourceClosureV1` and `rustSourceCountsV1` measured the five host-limit candidates with wasm32-wasip2 target cfg and no testing features. Reproduce with `raster-wasm-source-closure.ts`; run 20261226T151856814Z-18651-x2lc0u. The closure walker is the same owner used by source admission. It is an estimate until compared against the exact release unit's cfgSnapshot and features.

| Owner | source files | bytes | active lines | declared byte/line limit |
| --- | ---: | ---: | ---: | --- |
| reactor-lifecycle | 12 | 224,061 | 3,587 | 262,144 / 4,000 |
| interpreter-runtime | 18 | 235,519 | 2,059 | default boundary |
| reactor-turn | 20 | 244,700 | 3,304 | 262,144 / 4,000 |
| runtime-ops | 9 | 234,556 | 1,857 | 311,296 / 4,000 |
| reactor-jobs | 6 | 112,703 | 1,447 | 262,144 / 4,000 |

The root Raster component depends on semio-plugin in its production dependency table; its test feature is dev-only. Semio-plugin directly depends on lifecycle, turn, runtime-ops and jobs. Their test-only source mounts are excluded by this cfg; actor-context-testing is separately optional. The interpreter runtime has not been proven to be in the guest dependency graph. The four cached plans in `m/u/p` are prototype host plans, not the Raster Wasm plan. No candidate is proven over its production limit and no crate was changed. A managed metadata query (20261226T152014607Z-21422-v9w551) was cancelled while waiting for capacity to avoid impeding the release.
