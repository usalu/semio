# Browser asset and JSX audit

All 24 unique cursor SVG URLs referenced by the shared CSS resolve to files in the asset source and at matching paths in the prior local Pages checkout. The release smoke checks HTML references and explicit component assets, but does not extract CSS `url()` references; it does not prove a new candidate serves cursor assets. The asset suite separately checks cursor source resolution and a synthetic referenced-copy case.

The production Vite command uses `--mode release` and `buildModeEnvironment`, which overlays `SEMIO_BUILD_MODE` but preserves inherited `NODE_ENV`. The installed Vite derives `isProduction` from `NODE_ENV` and defaults `jsxDev` to its inverse. Thus an inherited development environment would emit development JSX despite the release mode; the failed candidate’s child environment and prebuilt input provenance were not observed here. A focused regression should build a small React entry in release under inherited development, check emitted bytes for development JSX and absolute filenames, and verify isolation and non-release behavior.

No source files or Pages files were modified; no build was started by this audit.
