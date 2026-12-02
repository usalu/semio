# fseventsd 6 GB (2026-11-30)

- fseventsd pid 101: 6.0 GB RSS after 8 days (4.1 GB earlier today). Spotlight is ruled out: `mdfind -onlyin .cache` returns 0 items, and every `.cache/b/*/m` image carries `.fseventsd/no_log` plus `.metadata_never_index` (existing silence policy).
- Culprit: Vite dev servers (bun `serve-generation3d-*.ts`, cwd = repo root, 5 live) use chokidar with `fsevents.node` (lsof pid 13174) on the whole repo. Vite ignores only `.git`, `node_modules` and `test-results`, so recursive FSEvents streams cover `.cache` (about 500 files/min from bazel in `.cache/b/t/m`), the replica and tickets. The streams keep `fseventsd` event history and per-client queues alive.
- Fix: `WORKSPACE_WATCH_IGNORED_V1` in `createWorkspaceViteResolveConfig` (`server.watch.ignored` plus write coalescing); the two ticket serve hosts set `watch: null` (static artifacts, `hmr: false`).
- Test: extended `createWorkspaceViteResolveConfig` case. Not run (long graph test); restart the running vite hosts to apply.
