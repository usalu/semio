# GIS release handoff review

The managed commands for the Map and Terrain bundles are recorded in [Registry build](REGISTRY-BUILD.md). Each uses the current catalog and managed component, renderer, engine, font and Canvas receipts. At the initial check, both Vite owner directories lacked an entry point and receipt. Run `20261228T171542927Z-79025-dc9g46`.

## Pages publication

`site/assemble.py <map-out> <terrain-out> <destination>` validates the complete staged candidate before publishing. The publisher installs files individually with atomic replacement, updates route entry points after assets, and removes stale files last. A filesystem error triggers rollback in reverse order. Rollback restores file contents, mode and modification time. If an identity check detects a later edit or another filesystem error prevents restoration, publication reports the affected files and the recovery copy directory under `🗑️generated/site`.

Readers can see the individual replacements during publication. The remaining race is a concurrent write between an identity check and its filesystem mutation. A process kill or machine shutdown can interrupt recovery. Native Windows behavior remains unverified. These checks used isolated fixtures and left the live Pages tree untouched.

All 14 assembly tests passed, including injected replacement and stale-removal faults, restored metadata, preserved recovery copies after a conflict and detection of a concurrent file creation. Run `20261228T171908844Z-91053-cq078x`.

## Variant outputs

Static Vite names JavaScript and assets by content hash. The two configurations use the same playground public directory and produce separate HTML entry points. Assembly writes those entries at `/map/` and `/terrain/` and checks exact bytes wherever the remaining input paths overlap. The earlier frozen build assembled successfully. Its separate Vite bundle directories have been cleaned, so the fresh candidate supplies the next overlap check.

The variants have distinct Vite owners and session directories. Both commands can refresh the shared catalog and read the same projection. Run the two managed commands sequentially against the verified scoped catalog. This handoff uses sequential execution until the concurrent owner path is verified.

## Vite receipt inventories

After both actual builds complete, run from the repository root with the retained output paths supplied by each managed owner.

```sh
repo tools exec --light bun -- <ticket>/site/verify-vite-receipts.ts <gis2d-out> <gis3d-out>
```

The verifier uses the repository artifact manifest schema and requires owners `os-dev:gis2d:react` and `os-dev:gis3d:react`. It checks that both directory paths are distinct, the manifest and physical file inventory match, and each variant contains `index.html`. It reports each manifest digest and file count. Obtain source freshness, variant identity and runtime behavior from the managed run evidence and candidate browser tests. The inventory scan uses a read-only filesystem walk without a native reader lease.

The fixture passed four assertions covering a valid publication, wrong owner, missing entry and missing manifest. Run `20261228T172707270Z-20565-xueqro`. Fresh Vite outputs remain pending.
