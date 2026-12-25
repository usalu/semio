# 🧭️ CAD production status, 2026-12-24 (state at 09:05)

Everything below names how it was seen: **browser** (driven by hand in the running editor), **test** (executed), **read** (only by reading).

## Run it
`production/boot-live.sh` builds and serves the live tree natively: `cargo cad` (22 to 47 min), `modules cad`, `catalog`, `serve` (http://127.0.0.1:6020). Heavy steps through `production/granted.sh <MB> <cpu> …` (capacity grant, or native fallback when the fleet share hangs). `SEMIO_NATIVE_TRANSPILE_BIN=~/.sbc/tools/semio-native-transpile` when the cache collector removed the tool. Own folders: `~/.sbc` (frozen sources, targets), scratchpad `ct` (native check and test target).

## Works (browser)
Four linked windows, House example, grouped Actions panel with 94 tools, search line, box and cone with live preview, values, area and volume, three fast clicks, commit by click, camera stays, select, undo and redo of one object, dimension edit in the inspection, display modes, X-ray, section with caps, edge hover, readable notices, step prompt, fillet prompt.

Seen with the last guest build (08:52): first start with empty storage opens House; box drawn; **page reloaded, the box is there**; fillet of a solid edge started from the search line, edge picked, radius with live preview, largest radius and volume, applied, undone and redone.

## Open, most important first
1. 15 native test failures of 399 executed (`compile-tests.md`, 08:35); the driver fixes the product ones (Demo example does not parse, first step of cone and shell, direction of an extruded wire, STEP names, one label, repeated point). These fixes are NOT in the served guest unless they were copied before 08:45.
2. Creating an object without any connected backbone (`a_commit_made_offline_…`): test setup or product not settled. In the browser a backbone was always connected.
3. After a reload undo stops at the reopened state: a box drawn before the reload cannot be undone. Decide whether history shall survive a reload.
4. Start takes 8 s with a warm cache and up to 30 s right after a build (prototype build, 352 MB guest, busy machine). No release build was made or measured.
5. Not executed: BREP kernel tests, whole-editor suites, repeat run of `backbone_commits` after the redo and reopen fixes, IfcOpenShell and OpenCASCADE checks of our exports.
6. Not seen in the browser: most of the 94 tools (box, cone and fillet were), layers, annotations, construction planes, clipboard, import and export, light theme, German, two real users.
7. The four extensions compile natively, no wasm was built; the app runs without them.
8. Missing: PDF export, surface extend, sub-object picking in the wgpu viewport, sync of nested changes made by time travel. A nested change that fails on a receiver leaves the parent edit applied (reported and retried).
9. Another machine (g1-m20) is publishing a feature in halves: missing files were fetched with `fetch-lost.py`; if the page breaks again run `boot-live.sh imports` and `missing-imports.py`.

## Reports
`audit-*.md` (morning state), `landing.md`, `tools.md`, `layers.md`, `annotations-planes.md`, `window-commands.md`, `ux.md`, `ux-2.md`, `speed.md`, `io.md`, `viewport-snaps.md`, `typescript.md`, `review-store.md`, `review-geometry.md`, `lost-files.md` (180 files another machine never published), `boot-live.md`, `compile-tests.md`.

## Guards
`check-reverted.py <frozen>` (files a sync set back), `check-module-paths.py`, `check-workspace-inheritance.ts`, `check-seams.py`, `fetch-lost.py`, `check-cad-readme-tools.py`, `repo limits`.

## Order of the user, 09:04: static site
"Finish cad end to end and return a build under `/Users/ueli/Documents/cad.semio-tech.com` that I can commit and deploy from the branch", served at `cad.semio-tech.com` (GitHub Pages, repo `usalu/cad.semio-tech.com`, branch `⛳wip`, holds `CNAME`, `README.md`). The user commits and pushes; we never commit there. Keep `CNAME`, `README.md`, `.git`.
Facts: guest module 352 MB, gzip 68 MB; Pages: 100 MB per file, no custom headers. Precedent: `static-site-1224.md` of ticket 26/12/14 GET-XLSX (packer `browser-bundle/distribution/packed`, `distribution script … site <folder> github-pages`, both newer on g1-m20). Owner: agent a95cf3afe453e6d10. Then: rebuild the guest with the driver's last fixes, publish again, test the folder with a plain static server.
