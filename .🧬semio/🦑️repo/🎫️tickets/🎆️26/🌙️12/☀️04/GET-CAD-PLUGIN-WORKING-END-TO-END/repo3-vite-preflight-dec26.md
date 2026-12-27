# repo-3 Pages Vite fallback preflight (2026-12-26)

## Read-only checks

Repo-3 is at `/Users/ueli/.l/3f08/s/repo-3`. Its Vite entry, CAD config, boot-progress source, TypeScript app root, generated catalog files (`🔌️plugins.json`, `🎠️playgrounds.json`, `📣️publication.json`) and `node_modules/vite/bin/vite.js` all exist. Node resolution from repo-3's package context resolves Vite, React and the React Vite plugin through the shared dependency store at `/Users/ueli/Documents/semio/.cache/b/d/m/j/2284918eb79014cc363f/node_modules`. The catalog JSON parses and includes the CAD plugin row (`cad:📐️cad`). This confirms the frontend source/catalog/dependency inputs are present; no Vite build was run.

## Engine availability

Correction: `production/build-engines.ts::restore` explicitly skips IDs present in `SITE_WITHOUT`. `publish-site.sh` defaults `SITE_WITHOUT=graph,spatial-session`, matching the two omitted delivery IDs, so those missing packages are not blockers. The helper requires complete packages, including `package.json`, for the remaining surface and editor deliveries. Repo-3 currently lacks those product roots; the safe store `~/.sbc/tools/wasm-packages` has complete surface and editor packages with manifests, and `~/.sbc/tools/fonts/🔤️guestslim-typst-fonts.bin` exists. Thus the wrapper's restore step can supply its required engine inputs without compiling engines.

The preserved `~/.sbc/w-v192r/.cache/b/p/m` also has complete raw surface and editor package roots and the font seed; graph and spatial-session roots are absent there. This is a valid read-only provenance source for those two packages. The existing `~/.sbc/site-v192r` is the published bundle and does not expose raw named engine files.

## Managed snapshot write boundary

The current wrapper must not run with repo-3 as `SITE_TREE`: `build-engines.ts restore` copies surface/editor packages into its product store and the shell bundle copies the boot instance into `BOOT_LIVE_ROOT/.cache/b/p/m/browser/prototype/instances/boot-live/cad`. Those writes cross the held managed-snapshot boundary. `SITE_SESSION` can be redirected, but that does not redirect the hard-coded products root.

## Shortest isolated route

Use a disposable copy-on-write source tree seeded from repo-3 and a separate writable copy-on-write product tree seeded from `~/.sbc/w-v192r/.cache/b/p/m`. In the disposable source only, link `.cache/b/p/m` to that separate product copy (the scripts have no product-root environment variable). Keep the original repo-3 and w-v192r paths untouched. Preserve repo-3's dependency access in the source clone; its current `node_modules` resolves to the shared dependency generation. Run the existing helper with `SITE_TREE=<disposable-source>`, unique `SITE_STAGE`, `SITE_SESSION`, and `BOOT_INSTANCE`, plus `SITE_WITHOUT=graph,spatial-session`. The product copy holds the complete surface/editor/font inputs and receives the new materialized CAD instance, while all source and product writes land in disposable COW paths. The current wrapper's final `publish` step is not needed for a local Pages candidate; use bundle/assemble/check only.

No source or product clone, build, or managed-snapshot mutation was started for this preflight.

## Isolated renderer staging

The copy-on-write freeze completed in 21 seconds at /Users/ueli/.sbc/w-r3dec26 (20261226T172701292Z-59540-47idnk). The same dependency projection now resolves Vite and React to the prior pinned external generation and workspace packages to this writable copy (20261226T172822063Z-68324-5h6cv8). The wrapper restored only surface, editor, and the Typst font seed into its private products directory (20261226T172828427Z-68941-gu4r51). The temporary browser session resolved the CAD guest.

The freeze filter had treated any directory named ⚡️cache as generated. The one affected authored module was recovered from the held snapshot and matched its managed execution hash. The helper now limits this exclusion to Semio metadata. The recovered copy resolved the full CAD Vite configuration with 20 aliases and 53 plugins (20261226T173046209Z-77628-ib6ld3), with its optimization cache and component instance both within the private products root. No files in the managed snapshot or Pages checkout were changed.

The exact-source renderer bundle was submitted as 20261226T173117519Z-80262-br65sz with a 1,500 MB reservation. Its session starts with the verified previous guest as a staging input. The original full guest job hit the host admission ceiling before compiling and the exclusive lane witness confirmed the records were intact. A 3,550 MB retry of the same captured source remains queued under the separate native lane hold (20261226T173026662Z-76820-l6njsy and 20261226T173032581Z-77102-unt0ju).


## CAD React import-closure follow-up (2026-12-26)

Ran the existing read-only `production/boot-live-imports.mjs` from both the scratch source `/Users/ueli/.sbc/w-r3dec26` and the live checkout. It bundles the actual CAD React entry with esbuild and writes no output files.

- Scratch: exactly two unresolved imports from `World3dHost/🟦️.tsx`, lines 57–58: `./✏️drawing-planes/🟦️.tsx` and the authored framework import for `mergeWorldDrawingBoundsV1`. Both are the plane-view-owned repair.
- Live: the same two plane imports plus a separate missing authored import at `World3dHost/🟦️.tsx:15`: `./🎮️canvas-device/🟦️.ts` for `useWorldCanvasDeviceV1`. That path does not exist in live. The scratch source version does not contain this import, and its actual entry closure did not report it.

No additional missing module was reported in the scratch CAD React closure. The live-only canvas-device import is a verified separate live-tree blocker if a frontend fallback uses live sources. No source was changed.
