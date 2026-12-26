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
