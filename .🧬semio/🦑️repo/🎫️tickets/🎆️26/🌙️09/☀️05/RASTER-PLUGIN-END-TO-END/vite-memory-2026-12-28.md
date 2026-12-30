# Vite memory admission

The native bundle-tree path in `site/release-chain.ts` invokes `vite-direct.ts` directly, without its own memory reservation. The earlier bundle-tree recreation notes explicitly say to run Vite through `repo capacity run` from the live checkout because unadmitted scripts have a 4 GB ceiling. The two current attempts crossed that ceiling at 4,255 and 4,400 MB. The 2,442 MB figure in the older release audit was from a different Dec 25 build and is not a bound for the present graph.

A governed retry can request 5,120 MB and one core via `repo capacity run --memory=5120 --cpu=1 -- repo tools exec --light bun -- <bundle-ticket>/site/vite-direct.ts <bundle-root>`, from the live checkout, waiting for admission. This is a proposed reservation above the observed crossing, not a measured sufficient peak. Retain the source-parity, shard and output-custody checks of the release chain; do not lower or bypass the warden cap. No build was run in this audit.

The current Raster Vite configuration already enables referenced assets, undeclared-graph omission, and four parallel file operations. A smaller peak from further graph changes is not established by existing logs. The direct script prints `process.resourceUsage().maxRSS / 1024 / 1024` as MB even though that API reports KiB; the historical 3–4 MB messages are therefore incorrectly scaled and do not establish its process-tree peak.

## Successful standard build

The full minified build completed in 11 seconds, with a Bun peak resident set of 2,686 MiB. The release completed through the standard Vite, Rollup, esbuild and runtime-copy steps. The build used `GOMAXPROCS=2` and `GOMEMLIMIT=512MiB` to bound the esbuild subprocess. These settings now apply to the release-chain Vite step. The successful direct run used the default process-tree allowance. No alternate minifier was used.

## Bounded Node release build

Repeated Bun jobs were stopped by the 4,096 MB per-script cap during Rollup graph construction, including 4,472 MB at four parallel file operations and 4,117 MB at two. At one operation and a 192 MiB esbuild Go heap target the warden stopped it at 4,132 MB. Periodic garbage collection alone did not make Bun reliable. The 5,120 MB reservation could not start under concurrent host pressure.

The tested Node 24 Vite run uses the production configuration, Rollup and standard minification. Vite's Node module runner cannot inline the CommonJS dependency loader. Vite's bundled configuration loads with a configuration-scoped CommonJS resolver and an explicit JSON import type for the host-capacity catalog. The graph compiled and wrote all 69 runtime files from 11 completed artifacts. Peak Node RSS was 1,843 MiB in run `20261228T032140139Z-49373-ggt4xj`. The usual Bun entry and shard validation passed separately in `20261228T032230437Z-50510-ajwuok`.

The ticket launcher accepts `--node` to validate the entry and shard in Bun before launching a bounded Node Vite phase. It preserves the same source and engine selection, exact plugin artifacts and standard esbuild output. The release chain reserves 3,072 MB for this route. Browser smoke and the full release gate still determine whether the candidate can be published.
