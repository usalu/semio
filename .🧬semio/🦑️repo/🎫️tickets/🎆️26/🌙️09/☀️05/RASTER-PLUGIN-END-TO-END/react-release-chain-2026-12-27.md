
## Release chain dry run, 11:20–11:40 UTC, December 27

### Passed
- Canonical linker: 2,313 modules, 0 problems (`site/link-distribution.ts`, run `20261227T112300123Z-74041-xurmd1`). Predates the three fixes below; the trial Vite bundle after them also binds cleanly.
- Catalog publication `preview` (writes nothing): 433 KB of output through `site/launch.ts`.
- `session raster` and `build raster react release` stop only at the missing catalog row (`requires current compiled descriptors: raster`, `Unknown production playground: raster`).
- All 11 release artifact inputs (3 wasm packages, Infinite fonts, 7 Canvas trees) have `.semio-artifact.json` receipts.
- Trial Vite bundle over the channel-25 prototype (`site/trial-vite.ts`, prototype mode, `--memory=2560`): 2,559 modules, built in 12 s, 122 MB. Not a working app: it starts and stops at `plugin-catalog-invalid: selected variant raster is absent` (the generated catalog is empty).
- Pack and publish of that bundle into a scratch copy of the Pages checkout (`site/trial-pack.ts`; no smoke, no license inventory, no evidence check): host image.semio-tech.com, 196 files, 123 MB, largest 20 MiB, 0 files over 25 MB, `.nojekyll` present, `CNAME` preserved, longest relative path 107 characters, no missing root-absolute asset reference. The component core is split into `semio-parts/`.
- Tests: omission 11/11, Vite builder 3/3, Raster static contribution 1/1.

### Fixed
1. `🧑‍💻dev/🏗️builder/🌐️vite/📦️release.ts`: `sessionRoot` was used and never defined, so every Vite config resolve threw.
2. `⚙️engine/🧭️omission/🟦️.ts`: the split into `🌐️vite/🟦️.ts` was half applied on this replica; Node imports reached the browser bundle (`"dirname" is not exported by "__vite-browser-external"`). Root module is now browser-safe; `release.ts` imports the plugin from `🌐️vite`.
3. `✏️s/🧑‍💻dev/🎭️variants/🖨️raster/🏗️builder/🌐️vite/🟦️.ts`: added `referencedAssets: true`. Without it 290 MB shipped and publication refused demo `.3dm` files containing `C:\Users\…` paths and a `package.json` with the user name.

### Open
- **Pages checkout holds foreign `index.html` and `404.html`.** Publication refuses them (`foreign-file: not written by an earlier publication`), at the very last step, after the full gate. `app.js`, `style.css`, `worker.js` do not collide but would stay served. The coordinator must remove these before full staging.
- **License inventory fails:** `cannot update the lock file 🌎️hub/Cargo.lock because --locked was passed`. An inventory from 07:25 UTC exists in `🗑️generated/`, which staging would silently use. Regenerate after the native build, once the lock is current.
- **Vite memory:** unadmitted it was killed at the 4,096 MB script cap (peak footprint 5 GB). Admitted with 2,560 MB it passed. Do not pass the 768 MB override for the release build. Release mode (minified) was not measured.
- **Wasm packages** (built Dec 26 21:45–21:57 UTC): accepted by the pipeline (receipts carry owner and file list, no source digest), but by mtime older than source: editor 26, surface 49, node graph 153 newer `.rs`/`Cargo.toml` files. No file with `wasm_bindgen` exports changed, so no rebuild is needed to link and bundle. A release claiming exact current source needs all three rebuilt.
- Release evidence, browser smoke and acceptance suite have not run on any candidate.

### Commands, from the workspace root
```sh
T="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END"
OS='🧰️framework/🛍️products/💻️os/🔨️modules'
export SEMIO_LAND_CACHE=/Users/ueli/.l/raster SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=release S_DATA_DIR=/semio SITE_PLUGIN_CATALOG="$PWD/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated"
unset SEMIO_RASTER_SITE_TASK_MEGABYTES

# 0. component (running under the GET-NORM native-exec.ts): components describe raster --profile release --facet browser
repo tools exec --light bun -- "$T/raster-descriptor-preflight.ts" .cache/b/p/m/browser/release/modules/🖨️raster '🌎️hub/🧩️compositions/🖨️raster/🧩️component'
# 1. license inventory
repo tools exec --light bun -- "$T/site/raster-release-inventory.ts"
# 2. catalog, then confirm the raster row
repo "$T/site/launch.ts" "$PWD" '✏️s/🧑‍💻dev/🧩️catalog/📣️publication/📜️script.ts' generate
grep -c '"variant": *"raster"' "$SITE_PLUGIN_CATALOG/🎠️playgrounds.json"
# 3. session
repo "$T/site/launch.ts" "$PWD" "$OS/🔌️plugin/📇️registry/📜️script.ts" session raster
# 4. Vite release (output is not emptied by Vite)
rm -rf "$OS/🧑‍💻dev/dist/release"
repo "$T/site/launch.ts" "$PWD" "$OS/🧑‍💻dev/🚚️distribution/📜️script.ts" build raster react release
# 5. pack + mounted smoke, keeps a proof; does not write the checkout
repo capacity run --memory=2048 --cpu=1 -- repo tools exec bun -- "$T/site/stage-raster-pages.ts" "$OS/🧑‍💻dev/dist/release" /Users/ueli/Documents/image.semio-tech.com --proof-only
# 6. preview the printed proof path
repo tools exec --light bun -- "$T/site/serve.ts" <proof-site> 0
# 7. full gate and Pages write (coordinator, after removing the foreign files)
repo capacity run --memory=3072 --cpu=1 -- repo tools exec bun -- "$T/site/stage-raster-pages.ts" "$OS/🧑‍💻dev/dist/release" /Users/ueli/Documents/image.semio-tech.com
```
Steps 0–1 and 4–7 were not run in this form; 2 ran as `preview`, 3 and 4 ran up to the missing catalog row.

## Rerunnable chain, 11:40–12:55 UTC

- `site/release-chain.ts` stages `link`, `component`, `inventory`, `catalog`, `session`, `vite`, `proof` (default end), `release`. `--from=`, `--to=`, `--light`; logs and timings in `🗑️generated/chain/`. It publishes only into a fresh `git clone --local` of the Pages checkout at `~/.l/raster-pages` (committed state: `CNAME`, `README.md`).
- Run from the workspace root: `repo tools exec --light bun -- "$T/site/release-chain.ts" --inventory-source=<snapshot of the successful native build>`; the snapshot is the `.l/raster/o/3f08/c/<id>` named in that build's run log.
- Inventory: rerun against the 12:27 CET build's snapshot (its Hub lock differs from live; live lock untouched): 159 crates. It now records source, lock digests and component digest, and staging refuses an inventory made for another program.
- Privacy scan (`site/release/privacy.ts`, 2 tests): local paths, user name, e-mail addresses (licence files excepted), source maps, compressed and split payloads included; staging fails on any finding. 0 findings on the trial pack.
- Native release build `20261227T120924092Z-52573-dv13p3` failed at 12:45 UTC: `E0432 unresolved import semio_os_store_engine_derived::replay_census`.
- Linker at 12:54 UTC: 1 problem, `missing export documentsForShellV1` in `📚️DocumentLibrary/🪝️shell/🟦️.tsx` (renderer change still arriving). Not edited.
- No release component yet; no proof.

## Replica catch-up from the hub, 12:55–13:04 UTC

The per-shell refactor had arrived only partly on this machine. The files below were replaced by the exact hub bytes (`repo fleet mesh call g1-server read`, digest checked); nothing was authored here. Previous local copies: `🗑️generated/replica-backups/` (name = first 12 hex of SHA-256 of the path, `.local`). Linker afterwards: 2,315 modules, 0 problems (chain stage `link` passed at 13:04 UTC). Not typechecked, not bundled and not run in a browser after this.

- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🐚️ShellScope/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🚦️input-order/🟦️.ts`
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/📤️adapter-exports/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🔶️scene/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📋️panel-hosting/menu-actions.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🗄️browser-documents/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🪝️shell/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧭️session/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🚦️held-input/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚦️held-controls/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🖌️paint-lane/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⌨️window-scope/mount.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔁️contributions-refresh/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧱️node-tree/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/📊️table-window/table-cell-pick.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/📊️table-window/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🗺️element-host-registry/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🪟️tree-windows/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🚦️input-order/🪟️cover/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/🧱️lifecycle-state-and-install/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📋️panel-hosting/🔸️search-items/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗄️shell-uri-documents/🟠️close-document/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📋️panel-hosting/🔶️brand/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📬️artifact-opening/🟠️open-entries/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧭️session/🪟️activity/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🖼️thumbnail/🌐️browser/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧵️backbone-worker/📬️document-event-messages/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/🗿️artifact-request-effect/🌉️bridge/🟦️.ts`

## Full hub catch-up, caller check and typecheck, 12:00–14:05 UTC

- Besides the first 33 files: every renderer/ui file differing from the hub by size was classified (175 hub-newer, 3 new, 0 local-newer or unpublished), then the transitive missing imports, then stale files in the typecheck's import chain. All exact hub bytes. List: `~/.l/raster-pages-backup/all-files.tsv`; previous versions under that folder (`second/`, `third/`, `fourth/`).
- No local-only edits: all 29 replaced first-batch contents exist in the shared store (`/Volumes/semio-store/v1/blobs`); later files were installed only when the local content was in the store and older than the hub's. `channel-adapter` was left (local newer).
- Linker after the 14:57–15:00 fleet arrival (15:05 CET): passes, three release fixes present. Catalog preview, `session`, `build` and the stage script stop exactly where expected.
- Typecheck (renderer project, `site/typecheck-renderer.ts`; baseline = same program with the backed-up contents overlaid): before 744 diagnostics (513 product, 231 test); at 14:50 CET 421 (205 product, 216 test); 93 product diagnostics not in the baseline, 112 already present. Measured before the 14:57 arrival; a later run did not get memory. Not repeated.
- `turnedCamera`: no occurrence left in Canvas2dHost or canvas modules.
- Product errors new since the baseline, by file and count:
  - `[imported] 📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🪞️agent-shell-state/🟦️.ts (46)`
  - `[imported] 📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/🟦️.ts (9)`
  - `[imported] 📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧩️shell-core-state/🟦️.ts (5)`
  - `[imported] 📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🟦️.tsx (4)`
  - `[imported] 📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔁️contributions-refresh/🟦️.ts (4)`
  - `[imported] 📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📋️panel-hosting/🟠️mode-windows/🟦️.tsx (3)`
  - `[imported] 📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx (2)`
  - `[imported] 📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🪝️shell/🟦️.tsx (2)`
  - `[imported] 📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx (2)`
  - `[imported] 🎠️kernel/🎛️activation-registry/🟦️.ts (1)`
  - `[imported] 📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/👆️pointer-and-drop/🔶️active-utility/🟦️.ts (1)`
  - `[imported] 📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/🟦️.ts (1)`
  - `[not imported] 📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🏗️dock-assembly/🎓️override-anchors-and-introduction/🟦️.ts (1)`
  - `[not imported] 📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔎️command-bar/🔸️command/🟦️.tsx (1)`
  - `[imported] 📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔎️command-bar/🟦️.tsx (1)`
  - `[imported] 📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖼️canvas-footer/🟠️footer-items/🟦️.tsx (1)`
  - `[imported] 📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖼️canvas-footer/🟦️.tsx (1)`
  - `[imported] 📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/🔄️reload-and-extension-callbacks/🟦️.ts (1)`
  - `[imported] 📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧵️backbone-worker/📬️document-event-messages/🟦️.ts (1)`
  - `[imported] 📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🗂️layers-session/🟦️.ts (1)`
  - `[imported] 📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🟦️.tsx (1)`
  - `[imported] 📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/📜️script.ts (1)`
  - `[imported] 📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🌳️tree-windows/🟦️.tsx (1)`
  - `[not imported] 📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🪟️window-panes/🟦️.tsx (1)`
  - `[not imported] 🤝️shared-worktree/🔁️replica/🧳️change-sets/🚦️gate/🟦️.ts (1)`

## Frozen bundle tree, 15:25–15:40 UTC

- `~/.l/raster-bundle`: clone (`cp -c`) of snapshot b6d2f9fb9b16, missing files filled from live without overwriting, `node_modules` stores cloned and every link kept inside the tree, staged artifacts cloned; plus `group-plan.ts`, `shell-core-state` (runtime TypeErrors fixed) and the newer transpile-receipt reader. Prepared by `site/bundle-tree.ts`.
- `release-chain.ts --root=<tree>` runs the tree's own copy of the scripts on the native runtime (the `repo` launcher refuses a second checkout); only the cargo inventory runs from live. `link` passed at 15:39 UTC; catalog `preview` works there.
- Interface digest recorded from the tree (`site/raster-interface-digest.json`); the Vite stage refuses any change before or after bundling.
- An unoptimised core (transpile receipt `optimization` not `applied`) is refused for every target but the proof folder (`site/release/optimization.ts`). Proof time limits scale with `RASTER_PROOF_TIME_SCALE`; start time and browser memory are logged as measurements of the unoptimised core, not of the product.
- `site/run-when-built.sh <snapshot> <tree>` starts the chain once the module is complete.
