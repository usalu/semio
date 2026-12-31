# GIS deployment

## Current channel 29 release

[Release verification](../shared/RELEASE-VERIFICATION.md) records the managed GIS and Stdio inputs, exact source custody, bundle manifests, browser results and the verified local Pages checkout. The current build is under `/Users/ueli/Documents/gis.semio-tech.com` and is pending the owner's commit and push. See [local handoff](../shared/LOCAL-HANDOFF.md) for what has passed and the remaining browser phases.

Both variants use the managed `dev browser-build <variant> release` route with the repository's catalog projection for GIS and Stdio. The named variants are `gis2d` and `gis3d`. Their Vite artifact inventories feed `verify-vite-receipts.ts` and `assemble.py`. The latter performs rollback-capable local publication with path, ownership and route validation. The verified assembly uses the optimized channel 29 components with gzip core delivery, the declared browser document library and the existing bilingual landing previews.

## Historical frozen build investigation

The following observations document the older provisional build and the constraints found before the managed channel 29 release. Use the current evidence above for release provenance and verification.

- The current frozen checkout is `~/.g/ui`; it exists. The materialized GIS browser module is `~/.g/state/b/p/m/browser/release/modules/🌍️gis` and includes its JavaScript, three core WASM modules, bridge, descriptor and receipt. The raw component at `~/.g/target-ui/wasm32-wasip2/release/semio_hub_gis_component.wasm` is absent. Existing site bundles and verified assembly are in this ticket's `🗑️generated`.
- Use the installed ingress command: `repo cargo --store=shared --configuration=release --parallelism=2 -- build --manifest-path '🌎️hub/Cargo.toml' --target wasm32-wasip2 --package semio-hub-gis-component --locked`. `--store=shared` uses the repository-managed shared target and can reuse its warm cache. The old `~/.g/target-ui` is a private target, not the managed store; do not point Cargo at it. Capture the managed artifact path using `--capture=<ticket>/🗑️generated/<name>.json` on a future run. The help documents a shorter `repo cargo build` form, but the coordinator observed the installed binary rejects it.
- The existing ticket's `publish.sh` runs `materialize.ts` on the raw WASM, then `all.sh` runs `catalog.ts`, bundles map and terrain with Vite, copies runtime assets, and runs `assemble.py`. These scripts bypass the repository ingress, use macOS paths/tools, and materialize.ts directly spawns the native transpiler, wasm optimizer and node. No supported repo-only command for supplying an arbitrary managed WASM artifact to that pipeline was established in this audit. `repo components describe gis --profile release --facet browser` is the documented managed component operation; its actual ability to reuse a particular artifact was not verified. Do not treat the old browser module as current without provenance checks.
- `assemble.py <map bundle> <terrain bundle> <target>` stages the pages, creates `/map/` and `/terrain/`, offline manifest, `.nojekyll`, and CNAME `gis.semio-tech.com`, rejects files over 100 MB, private paths, private network addresses and token patterns, checks identical shared files, preserves destination README and .git, and atomically replaces managed files. The destination `/Users/ueli/Documents/gis.semio-tech.com` exists with these routes and artifacts. No push or live publication was performed.
- `repo show projects` failed: this machine lacks the sealed graph partition. The documented recovery is `repo graph --graph-policy=fresh`; no rebuild was started during this read-only audit.


## Portable publishing paths

The assembler rejects incoming file or directory aliases that differ only by Unicode normalization or case, Windows reserved paths, and stage or destination paths above 256 UTF-16 code units. Validation precedes changing the destination. The alias and length regressions reproduced publication before the checks were added. All eight assembly tests now pass. Production-shaped staging has 1,231 files and no collisions or reserved names. The verified Pages destination's longest absolute path is 155 UTF-16 code units. Native Windows execution remains unverified.
