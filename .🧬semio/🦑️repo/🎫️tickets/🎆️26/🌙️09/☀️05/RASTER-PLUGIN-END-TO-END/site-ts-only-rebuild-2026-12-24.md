# 🟦️ A TypeScript-only change in a test site, without a full playground run

2026-12-24. Written by reading the scripts; **none of these steps was run here**. `T` is this ticket folder, `APP` is `/private/tmp/p6/app`.

## Which case is it?

| Changed source | Ends up in | Rebuilt by |
|---|---|---|
| Page, React shell, renderer, shell stores (anything Vite bundles) | `🧶️bundles/`, `index.html` | steps 1, 3, 4 |
| `T/site/routes.js`, `T/site/boot.js`, `T/site/pack.ts` | `semio-routes.js`, `semio-boot.js`, head of every script | steps 1 (only with a new output folder), 4 |
| `…/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🟦️.ts` | `🔌️plugin-modules/🧵️shard/🟨️shard-worker.js` | steps 1, 2, 3, 4 |
| `🌉️component-bridge-source`, `🪢️host-shim-source` | `🔌️plugin-modules/🖨️raster/🌉️bridge.js`, `🟨️.js` | **not by this route**, see "Bridge and host shim" |

## 0. Preconditions

- `APP` holds the finished build of the live site: staged component modules in `.cache/b/p/m/browser/release/modules`, engines, fonts, session files in `.cache/b/p/m/browser/release/sessions/raster`.
- Nothing else builds in `APP`; at least 14 GiB free.
- `repo` runs inside `APP` only, never in `/Users/ueli/Documents/semio`.

## 1. Bring in the change

Edit the file under `APP` directly (keep a copy of the original). Do not use `T/site/sync.py` for a test site: it copies every difference of `/private/tmp/l2` into `APP`, Rust included, and deletes step markers.

`APP` has already moved past the site's component build (surface paint, world, styling and stdio manifests changed 15:03 to 15:47 on 2026-12-24). That does not touch the staged component, but any TypeScript changed there since 15:56 also lands in the new bundle. Check with `find "$APP" -newer /private/tmp/p6/site-v1/semio-site.json -name '*.ts*' -not -path '*/.cache/*'`.

## 2. Only for the shard worker: stage `support`

`SupportScript` (`…/🏗️materialization/🚀️commands/🟦️.ts`) writes `shardWorkerSource()` into the release module root. The package target is `@semio-tech/framework-plugin-web:support`:

```
cd /private/tmp/p6/app
SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off SEMIO_BUILD_MODE=release \
  repo run @semio-tech/framework-plugin-web:support
```

Unverified: the target run goes through the graph and may want a session step first. `SEMIO_BUILD_MODE=release` is what selects the release module root.

## 3. Bundle

What raster-site used (`T/site-release-bundle.sh`), unchanged:

```
bash "$T/site-release-bundle.sh"
```

It sets `SEMIO_STATIC_SITE=1 S_DATA_DIR=/semio SEMIO_BUILD_MODE=release SEMIO_LANGUAGE=en SITE_PLUGIN_CATALOG=$APP/.cache/b/p/m/browser/release/sessions/raster` and runs `repo T/site/launch.ts APP <dev>/🚚️distribution/📜️script.ts build raster react release`. This calls Vite only: no Cargo, no transpile. Keep `S_DATA_DIR=/semio`, else documents are lost on reload and saving is refused.

Output: `APP/.cache/b/p/m/vite/release/df981374d175a1b5/out`. The folder is not emptied first (`emptyOutDir: false`); check that `index.html` has a new time.

Vite checks the staged modules against their receipts (`…/🚚️distribution/🔌️components/🟦️.ts` and the browser receipt), so hand edits in `modules/🖨️raster` can be refused.

## 4. Pack into a new folder and serve on a free port

`pack.ts` refuses an existing output folder. `/private/tmp/p6/site-v1` is the live test site; do not reuse its name.

```
cd /private/tmp/p6/app
OUT=/private/tmp/p6/site-ts1
repo "$T/site/pack.ts" .cache/b/p/m/vite/release/df981374d175a1b5/out "$OUT" \
  --host image.semio-tech.com --license LICENSE.md --modules node_modules \
  --packages react,react-dom,three,katex,@react-three/fiber,pdfjs-dist \
  --notice-file "🧰️framework/🔨️modules/🖼️assets/📃️list/⚖️licenses.csv"
repo "$T/site/check.ts" "$OUT" --host image.semio-tech.com --forbid "$USER"
repo "$T/site/serve.ts" "$OUT" 6180   # check first: lsof -nP -iTCP:6180
```

`serve.ts` runs in the foreground; start it detached and note its pid. A new port is a new origin, so it has its own documents and cache.

## Bridge and host shim

`bridge.js` and `🟨️.js` are written when a component module is published (`publishComponentModuleV1`), which belongs to the raster `component` target: it starts from the Rust component and re-uses cached stages only if nothing in Rust changed. No narrower target was found by reading.

For a **diagnosis only**, the generated file can be edited in a copy of an already packed site (`cp -c -R site-v1 site-x`, edit `site-x/🔌️plugin-modules/🖨️raster/🌉️bridge.js`, keep the prepended routes block at the top). No pinned hash covers it in the browser. Such a site is not a build of the sources and must not be published.
