# Boot and commands fail after the collector retired a build image

## Symptom

- g1-m12: service crash loop `Unexpected error: stat .../.cache/b/d/m/j: no such file or directory` (launcher, Go) after `collect.jsonl` retired image `d` and `r`.
- g1-m17: `Internal error: ENOENT ... lstat '.cache/b/o/image.json'` in stage native 1/5 after image `o` was retired.
- g1-m01 is healthy (service log shows normal loop turns), so it is not affected.

## Root cause

1. `meshRetireImagesV1` (mesh sidecar, gate verb `collect`) retires an image by removing `fixed.dmg`, `image.json` and the mount directory only. The folder `.cache/b/<name>` stays behind as a half folder (`usage`, `v`). Readers treat a folder without receipt as a born image with a missing receipt (raw `lstat image.json` ENOENT) instead of "never born", the state every opener already births from.
2. The launcher (`workspace-namespace`, `ClassifyWorkspaceNamespace`) stats the declared dependency store `.cache/b/d/m/j` when the `node_modules` link target exists, and returned the raw stat error when the store was gone, so nothing starts, not even the boot program.
3. The fixed-images opener only attaches images that still have `fixed.dmg`; it cannot see a retired image.

## Fix (generic for every collectable image: d, o, r, g, t, ...)

- `mesh/🟨️.mjs`
  - `meshRetireImagesV1`: after the image is removed, the whole folder goes when only remnant names are left, so a retired image is exactly a never-born image and every reader and opener takes the existing birth path. No per-reader patch.
  - `meshRemoveImageRemnantsV1` (new): removes already existing remnant folders (no backing, no receipt, only `m`/`usage`/`v`, empty and unmounted `m`; never `birth-*`, never repository-owned `l`/`p`).
  - `meshHealDependencyLinkV1` (new): removes the `node_modules` link when the declared store `.cache/b/d/m/j` is gone, so the launcher sees a cold namespace, publishes the local packages and the dependency owner births image `d` and syncs.
  - `meshCollectV1` runs both heals at the start and the end of every collect, even when disk is fine (so the `collect` verb repairs a worker whose daemon is dead).
- `mesh/🧬️schema/🔣️.json`: policy `dependencyStore`, `imagesDirectory`, `imageRemnantNames`; notices `mesh.image-remnant-removed`, `mesh.dependency-link-retired` (en, de).
- Launcher `workspace-namespace/🐹️.go`: a missing declared store with an existing link target is classified by the same rule as a detached store (declared generation shape: `detached`; anything else: refusal with the remedy `repo dependencies sync --all`), never a raw stat error.

## Tests

- `mesh/🧪️tests/🟦️.ts` (48 existing tests still pass, 49 total): `dependency link` (fixture `🧫️fixtures/dependency-link.json`) and `retired build image leaves no half folder` (fixture `🧫️fixtures/image-remnants.json`).
- Launcher: new row `attached-foreign-target-store-missing` in `🚀️launcher/📦️workspaces/🧫️fixtures/🔌️detached.json`, driven by `TestWorkspaceDetached` (refusal with remedy, link untouched). The Go run through `repo run @semio-tech/repo-launcher-go:test` was started but the machine queue was saturated by sealed-snapshot promotions; see the final report for the state.

## Reaching the workers

The fix lives in the gate (sealed with the code snapshot), so it needs no launcher rebuild (a rebuilt launcher would invalidate the macOS file access consent marker, `launcher.json` sha256). Path: sealed snapshot of the tree on the coordinator, then boot channel for workers with a running daemon (m17), `adopt <digest>` for m12 whose daemon is dead, then `collect` on the worker.

## Operator commands

```
repo fleet mesh call g1-m12 adopt <digest of the newest snapshot containing meshRemoveImageRemnantsV1>
repo fleet mesh call g1-m12 collect
repo fleet mesh call g1-m17 collect
repo fleet why-not-ready m12
repo fleet why-not-ready m17
```
