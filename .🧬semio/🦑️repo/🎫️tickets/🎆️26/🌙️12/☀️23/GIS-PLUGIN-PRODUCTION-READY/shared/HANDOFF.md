# 🧭️ Handoff (24 December, 05:45)

Enough to continue in a fresh session. Details: `integration.md`, `app-test.md`, `../gismap/audit.md`, `../gisterrain/audit.md`.

## State
- Features are written for map and terrain; both scopes are frozen. Known gap: WGPU terrain measuring has no typed coordinates and no profile table; document thumbnails have no framework mechanism.
- Passed: tiled map crate 88 Rust tests; map window config 18 Rust tests; all terrain TypeScript tests and 165 `TiledMapHost` tests (as the sessions report).
- Never tried in the running app, neither React nor WGPU.

## Builds (one slot, they run without a session watching)
| Job | Log | Script |
|---|---|---|
| gismap tests, 19 packages; at 05:39 in package 4, no error | `gismap/🗑️generated/gismap-test.log` | `gis-tests.sh` |
| gisterrain tests, 7 packages | `gisterrain/🗑️generated/test-ws.txt` | `gis-tests.sh` |
| terrain surface tests, world check | `gisterrain/🗑️generated/test-surface.txt`, `check.txt` | `gis-cargo.sh` |
| WGPU renderer check | `gismap/🗑️generated/renderer-check.log` | `gis-cargo.sh` |

Summary of all logs at once: `sh shared/watch-tests.sh 0`. The renderer result also goes to the graph rewriting session (errors in node graph files).

## Target (24 December, user)
A static site with the 2D map and the 3D terrain (React) in `/Users/ueli/Documents/gis.semio-tech.com` (repository `usalu/gis.semio-tech.com`, branch `⛳wip`, `CNAME` present). Only write the files; the user commits and deploys. Builder: `🧑‍💻dev/🚚️distribution/📜️script.ts build <variant> react <prototype|release>`; it bundles components that are already staged. FEM is not part of this.

## Results
- `gismap-snapshot` failed: `serde(deny_unknown_fields)` missing on four test-only derives in `🧬️schema/📍️feature/🦀️.rs`; fixed at 07:05, also two in terrain `👁️view/🦀️.rs`. Rerun that package.
- The graph rewriting session's check runs after gismap, then the terrain tests start by themselves. The renderer check is withdrawn; the React site does not need it.

## Next
1. Fix all errors together, rerun only the failed packages (`gis-cargo.sh test -j 2 --manifest-path … -p <package>`). Check that the log shows "Compiling" for the changed crate, the overlay once reused an old one.
2. Order and commands for the app: `app-test.md` 1.5. Before that, is the xlsx stage `cas` landed? If not, the hub build needs the stand-ins of `fill-ins/`, so it has to build from the overlay.
3. App test: React map, React terrain, then WGPU.
4. Remove `🗑️generated`, run `overwritten.py`, close the ticket.

## Traps
- A whole-workspace test run asks for 6 GB and never starts; use `gis-tests.sh`.
- `fill-ins/` are stand-ins for unfinished code of other machines. Never copy them into the live tree.
- Other sessions share the build slot (`~/Library/Caches/semio-gis-build.lock`).
- Usage: 88% of the week at 05:39, reset on 30 December 22:00. No polling, no interim reports, few agents.
