# ISO 16757 STEP Dependency Recovery

The editor manifest omitted the direct internal STEP geometry and Semio session dependencies required by its selected STEP producer. Both exact path declarations were recovered from `.cache/f/lost/1796954987750-000012-g1-server` and verified against the live package manifests. No application source or other workspace manifest was changed.

Managed offline Cargo metadata resolved the ISO workspace lock and added 54 required packages (`20261213T181601459Z-91608-rhn17d`). A second full offline metadata pass with `--locked` succeeded (`20261213T181607203Z-91702-jgs4h0`); the lock records both packages as direct editor dependencies. No full compile or native test was started.

The generated Play component registry selects `🌎️hub/🧩️compositions/📕️norm/🧩️component/📦️packages/🦀️rust`, which uses the separate `🌎️hub` workspace. Its lock already contained both crates as transitive packages but lacked their ISO editor edges; locked offline metadata refused to proceed (`20261213T182003159Z-94046-koygmm`). Managed offline metadata refreshed the hub lock (`20261213T182010470Z-94109-y14yt6`), and a locked offline metadata pass filtered to `wasm32-wasip2` succeeded (`20261213T182020625Z-94214-xchjd4`). Both editor edges are present in that lock. The already-held Play snapshot predates this refresh; no browser build or WebAssembly compilation was run.
