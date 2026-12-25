# 📦️ Static release of nest 2D and 3D for `nest.semio-tech.com`

Nothing here has been compiled or built. Target `/Users/ueli/Documents/nest.semio-tech.com` is untouched; write it only when the main session says so.

## Shape

- `/` (and `404.html`): `nest-release/index.html`, English and German side by side, no default language, no script.
- `/2d/`, `/3d/`: one direct Vite build per variant (`SEMIO_PLUGIN=nest2d|nest3d`, base `/`, mode `release`). Each build's page goes to `2d/index.html` or `3d/index.html`; everything else is merged at the root, so identical hashed assets and the one plugin module are stored once. Two different files under one path fail the assembly. Real directories, so each address survives a reload.

## Recipe (adapted from the Remodel ticket)

1. `nest-component.sh release` builds the component and its descriptor.
2. `nest-copy.py` clones the live tree to `~/.nb/pg` (never into Remodel's `~/.rb`).
3. `nest-site-build.sh` refreshes the copy, applies Remodel's `🐍️site-build-pg.py` there, builds both variants and runs `nest-release/assemble.py`, writing `🗑️generated/site`. Components must be staged for release and the playground sessions published in the copy first.

The assembler adds `.nojekyll` and `CNAME`, drops the development script and unused assets, and fails on files over 100 MB, source maps, local or private addresses, local paths and token shapes. It and the start page were checked on synthetic inputs only; the build scripts have not run.

## Caching

The assembler fails on any file under `assets/` whose name carries no content hash, and prints every other unhashed file as one to serve without long caching. GitHub Pages caches every file for 10 minutes and takes no header configuration, which satisfies this.

## Why not the existing targets

`release-export` / `release-verify` publish the whole play site (every pane, puzzle wasm, map tiles). `generate-distribution` covers one spatial engine. Neither yields a nest-only site.

## Cargo builds, in order

| # | Build | Source |
|---|---|---|
| 1 | `nest` component, 2D, wasm32-wasip2 (`nest-locked.sh`) | task |
| 2 | descriptor emitter (`@semio-tech/os-plugin-describe-rs:release-tool`) | release dependencies |
| 3 | native transpiler (`@semio-tech/os-plugin-native-transpile-rs:release-tool`) | release dependencies |
| 4 | surface engine wasm (`@semio-tech/framework-surface-rs:wasm`) | play bundle dependencies |
| 5 | editor engine wasm (`@semio-tech/framework-editor-rs:wasm`) | play bundle dependencies |
| 6 | node graph engine wasm (`@semio-tech/framework-os-node-graph-rs:wasm`) | play bundle dependencies |
| 7 | `nest` component again with 3D (after `nest3d-wire.py` and `repo dependencies lock --all`) | task |
| 8 | `nest` component, release profile | release pipeline |

Component and descriptor build in one command: `nest-component.sh release` (`components describe nest`), as Remodel does.

The list is read from target dependencies, not observed: 4 to 6 may not be needed by nest, and the dev serve or Vite build may add more. No durations are known.

Between 1 and the first start: descriptor, then `repo run @semio-tech/s-dev-composition:generate` (no `nest2d` dev target before that).

## Open

- Base path: module routes (`MODULE_PLUGIN_ROUTE`) are build aliases, but runtime fetches under `/2d/` are unverified.
- Threads: play.semio-tech.com runs from GitHub Pages without headers, and its shard worker creates no shared `WebAssembly.Memory`. Expected: no COOP/COEP needed. Unverified for nest.
- 3D wiring is not applied: `nest3d-wire.py` edits shared manifests that need a lock run, which would disturb the running builds. It takes seconds when the queue opens.
