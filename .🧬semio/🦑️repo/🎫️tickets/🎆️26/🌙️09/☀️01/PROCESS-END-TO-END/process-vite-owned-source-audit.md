# Process Vite owned-source path audit

Read-only source trace, 2026-12-28. No build or artifact inspection was performed.

The marker `SEMIO_OWNED_SOURCE_SNAPSHOT` differs from the generic `SEMIO_SOURCE_SNAPSHOT` guard used by the snapshot front door (`🏗️build/📸️snapshot/🚪️door/🟦️.ts:94–102`). Repository-wide tracked-source search found its only production assignments through `ownedSourceSnapshotEnvironmentV1` in playground orchestration (`🎛️commands/🛠️dev/🎮️playground/🟦️.ts:276,829`); the generic snapshot source door does not itself assign it. This does not establish the running command’s actual environment or prove that no other process passed it in.

In ordinary `BuildScript`, `distributionSourceV1` obtains the base `products` partition and computes `distributionArtifactInputsV1(products, ...)` (`🚚️distribution/📜️script.ts:64,75–85`). `siteEngineEnvironmentV1` preserves the supplied `process.env` (`🚚️distribution/🧩️engines/🟦️.ts:8–17`). The build passes that environment to `buildViteArtifact` (`📜️script.ts:112`), which retains authored variables through its compiler environment and child spawn (`⚡️caching/🌐️vite/🟦️.ts:81–96`). Vite selects `ownedSourceProductsRootV1` (`🏗️builder/🌐️vite/🟦️.ts:58–61`); that helper holds the owned source marker and selects `products/c/<digest>` when it is valid, else base products (`♻️activation/📂️paths/📸️source-cut/🟦️.ts:18–20`).

Thus an inherited valid owned-source marker can make the actual Vite engine/flow path differ from the artifact request root. Plain `--source=snapshot` alone has not been shown to create that marker: validate the canonical target’s child environment and exact requested/consumed artifact paths before claiming this mismatch caused a failure or choosing a repair. No runtime outcome is asserted.

## Active canonical environment at 12:47 UTC

Managed observation `20261228T124753578Z-3118-zb7hgz` filtered the process table to variable-presence booleans. Current canonical scheduler parent 35208 and build child 78485 both have `SEMIO_SOURCE_SNAPSHOT` and `SEMIO_WORKSPACE_ROOT` and lack `SEMIO_OWNED_SOURCE_SNAPSHOT`. This corroborates the authored separation on the actual generic snapshot path. The eventual Vite process and its output namespace had yet to exist at the observation.
