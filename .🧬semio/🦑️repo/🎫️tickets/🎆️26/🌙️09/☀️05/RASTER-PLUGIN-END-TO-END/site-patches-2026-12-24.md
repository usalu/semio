# 🩹️ Differences of the site build tree (`/private/tmp/p6/app`) from l2n

2026-12-24. `T` is this ticket folder. A plain copy of l2n over the build tree removed these three times before the 6179 page bundle built.

## Code patches, now one file: `T/site/site-only.patch`

Applied by `T/site/sync-build-tree.sh <source tree>` after every copy; it stops with an error and patches nothing if the patch does not apply. Checked with a dry run against l2n of the 21:10 freeze; the script as a whole has not been run.

| File | Change | Why the site needs it | Real fix |
|---|---|---|---|
| `📜️script.ts` | guards `withOrchestratorCapacityV1` with a `typeof` check | the build tree's repository library does not export it | none needed in l2n if the tree is refreshed with its library (not investigated) |
| `…/🌐️vite/🟦️.ts` | Flow delivery as for `serve`; engine facet `renderer` for builds | no Flow and no Puzzle product exists in the site build | `distribution-declared-engines-on-l2n.patch` |
| `…/🌐️vite/📥️artifacts/🟦️.ts` | no Flow publication reader for a build | same | same |
| `…/🚚️distribution/📜️script.ts` | artifact inputs `engines: "renderer"` | same | same |
| `…/🚚️distribution/🟦️.ts` (1) | dependency files are named by their `node_modules` coordinate | the dependency store keeps them under `.cache/…/node_modules` | `distribution-installed-coordinate-on-l2n.patch` |
| `…/🚚️distribution/🟦️.ts` (2) | an unowned chunk or asset gets a default name and a `SITE-UNOWNED` log line (now with module ids) | the layout has no owner row for them | open, see below |

## Not patches: rules of the copy and of packing

- Not copied from the source tree, because the build tree's own steps write them: `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/**`, `🌎️hub/🧩️compositions/🖨️raster/🧩️component/{🔣️.json,🛂️.descriptor.semio}`, `*.lock` (offline lock refresh). A change of the committed catalog therefore needs a `session` step in the build tree.
- After packing: two development files `🖼️assets/📦️packages/🟦️typescript/{package.json,tsconfig.json}` are removed; `T/site/prune-unused.py` removes unused demo media (not yet part of 6179).
- Canvas assets were staged by hand once (`stage-runtime-assets`) and are still in the build tree's cache.
- Environment of the bundle: `T/site-release-bundle.sh`. Renderer engines: `T/site/engine.ts`.

## Real fixes written for l2n

| Patch | What was run |
|---|---|
| `T/distribution-installed-coordinate-on-l2n.patch` (plus one layout row and one case in `🧪️cases.json`) | chunk and asset cases of the file through bun: 7 pass |
| `T/distribution-declared-engines-on-l2n.patch`: `frameworkOsDeclaredEngineProductsV1` derives Puzzle and Flow from the playground's `engines`; an empty declaration keeps the whole roster; `editor` and `graph` stay for every shell | the helper through bun for raster, flow, puzzle and an empty list; all patched files parse. **No typecheck, no test added, no Vite build** |

## Open: owner rows for unowned outputs

Not written: four of them are shared-runtime chunks without a facade, and their module ids were not logged in the 6179 build. The next build logs them. Seen: assets `🔤️MapLabelSans.ttf`, the React renderer's `🟦️.css`; chunks `pdf.worker.min.mjs?url`, the React renderer `🟦️.tsx`, `🪝️host-ports/🟦️.ts`, four without facade; and with Flow absent, the Flow source runtime and two Flow stubs (these three go away with the engines patch only if the layout needs no owner for stubs; not verified).

## Unused demo media: evidence

Packed 6179 site (243 MB):

- Browser, own tab on 127.0.0.1:6179, start with the demo document: 59 resource requests, none for an image, video, or anything under `🖼️assets/🖼️images` or `🖼️assets/🌱️metabolism`.
- References in scripts, styles and HTML: `🖼️assets/🖼️images` (109 files, 102.5 MB): no file name occurs. `🌱️metabolism` (323 files, 44.7 MB): the 90 `.glb` meshes (22.0 MB) and 2 `.json` are named by the mesh catalog in the bundle; the 200 `.3dm`, 29 `.svg` and 2 `.png` are not.
- The only other listings of those files are `.semio-artifact.json` (the staging manifest) and `🧾️sources.json`; neither was seen to make the page fetch them.

`prune-unused.py` on a copy: 340 files, 125.2 MB removed, 92 kept; 243 MB to 123 MB. The pruned copy was not opened in a browser. Only one start was observed: a feature never exercised could ask for a removed file.
