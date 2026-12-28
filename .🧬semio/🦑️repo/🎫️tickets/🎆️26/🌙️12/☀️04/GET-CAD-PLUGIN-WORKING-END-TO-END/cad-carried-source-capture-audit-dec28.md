# CAD carried-source capture route (2026-12-28)

## Finding

The repository has a light, source-only managed snapshot entry, but no current single command that leaves a leased snapshot root ready for `repo fleet run cargo carried`. The capture command is `repo ./🏗️build/📸️checkout-snapshot/📜️script.ts capture --workspace=/Users/ueli/Documents/semio` from `🧰️framework/🔨️modules/🏃️process`. Its JSON reports the content-addressed `root`, `digest`, `files`, `links`, and `bytes`; capture does not enter the repository build graph or run a Cargo build. The default capture may run offline lock settlement. The command process exits after printing its result, so its process-scoped snapshot holder does not survive as a caller-owned lease.

The same source API, `captureCheckoutSnapshotV1`, can be used by a long-lived caller and is the repository-owned exact capture primitive. It holds the captured generation under the caller process; `holdCheckoutSnapshotV1` is available to establish an explicit holder. `captureComponentRunSourceV1` also returns a held, digest-verified generation, but it is a build-driver route and prepares component owners and settles workspace Cargo locks, so it is not the lightweight capture-only choice. The prior `components describe --snapshot-sources` capture produced a digest-addressed snapshot but continued through component description/build work; it is not a capture-only entry.

## Transfer compatibility and bounds

The snapshot policy excludes `.git`, root `.cache`, `target`, generated-output trees, and `.DS_Store`; carried-source independently excludes `.git`, `.cache`, `node_modules`, `target`, `.DS_Store`, and the repository ticket subtree. Both source and carried content limits are 8 GiB (`8,589,934,592` bytes). Carried-source checks every selected file, rejects non-file entries, and sends only after its complete scan; its per-file ceiling is 1 GiB and file-count ceiling is 1,000,000. Snapshot `node_modules` entries may be recorded as link rows, but carried-source prunes every `node_modules` path before checking its entry type. Any other retained link row is a concrete transfer blocker.

A no-upload preflight for a captured root can use the snapshot verifier and row ledger, then apply the carried path policy to each file row and sum `lstat` sizes only for admitted files. Require a verified exact snapshot digest, zero path-policy refusals, every remaining link under `node_modules`, <=1,000,000 admitted files, each admitted file <=1 GiB, and total admitted bytes <=8 GiB. `verifyCheckoutSnapshotV1` verifies the snapshot generation; `readCheckoutSnapshotRowsV1` provides file path/hash rows. The carried policy is authored in `🧳️carried-source/🧬️schema/🔣️.json`; `carriedPathIsV1` is the authoritative path predicate. A simpler conservative gate is the snapshot receipt's total byte count <=8 GiB, followed by the exact row/path/link checks; receipt bytes can overcount paths that carried omits but cannot understate the admitted file payload.

## Route recommendation

Use the snapshot API and carry operation in one live caller so the managed generation remains held until the carried scan has finished. The existing capture script is useful to measure the source and verify the capture mechanics, but its emitted path alone is not a durable lease. The `cargo carried --source` argument accepts a directory or a previously sent manifest digest, not a snapshot request; it performs source send itself and has no dry-run capture mode. No source was copied or uploaded for this audit.

## Source evidence

- `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/📜️script.ts`: capture/verify command and JSON result.
- `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts`: `captureCheckoutSnapshotV1`, holder recording, snapshot digest verification, row reading, and source selection.
- `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧬️schema/🔣️.json`: 8 GiB snapshot cap and exclusions.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧳️carried-source/📤️send/🟦️.ts`: carried walk, limits, scan, and upload boundary.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧳️carried-source/🧬️schema/🔣️.json`: carried exclusions and 8 GiB/1 GiB/file-count limits.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts`: component-run capture and Cargo lock settlement.

## Scoped CAD runner

A read-only census of the repository's 18 declared source roots found 203,935 regular files, 2,018,292,791 bytes, a largest file of 61,884,464 bytes, and no credential-named or unsupported entries after the generated-output exclusions (`20261228T090155897Z-45711-hk6c16`). The 43-character worker lane prefix leaves 213 UTF-16 code units for a relative path. The current source-only path preflight `20261228T090828705Z-62380-a8n555` found ten longer entries, all renderer, GIS or Energy test fixtures. The compact prefix closure excludes those ten test paths and preserves the remaining source for the CAD release build. It does not alter any live file.

The bounded managed capture is queued as `20261228T090638795Z-57767-qo1hlg`. It uses the official snapshot API, no graph or Cargo build, no offline lock rewrite, exact current Hub lock SHA-256, and the normal capacity grant. The ticket runner separately opens the source generation under the managed existing-snapshot lease, checks the ledger, content limits and Hub path graph, and calls the official signed `cargo carried` operation. The stale capture witness `20261228T090850587Z-63342-yskbgh` proved the runner rejects an older Hub lock before reaching the uploader.

The command omits requester checkout cursors for carried source. A separate worker admission defect still calls the live cut reader with an empty requirement and rejects the request when that reader returns undefined. The fix is scoped to authenticated carried Cargo with no live source prerequisites. Worker readiness, any declared implementation floor, exact source hashing, locked Cargo and result verification remain required. No source was uploaded during the census or stale-input witness.

