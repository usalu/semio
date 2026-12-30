# BIM overlay preflight and native stage limits

`overlay-preflight-1229.py` is read-only for live, NEXT, the overlay, and stages. It checks all 13,196 manifest entries against the recorded live/NEXT/result prefixes, the complete 85-file hand-carried snapshot and inventory, 14 recorded deletions, full SHA-256 pins for the 17 reviewed current NEXT inputs, full base hashes and exact contextual patch application for five current-live patches, and full hashes of the review documents and manifest. Proposed reconciliations and the other overlay bytes are held in memory; only short metadata is written to `🗑️generated/overlay-preflight.json`. The output digest includes the full path and SHA-256 of each proposed write except the Hub lock.

Run from the repository root through `repo tools exec --light python -- <ticket>/overlay-preflight-1229.py`. Exit 1 means blocked, including the intentional managed stage lock gate; exit 2 means invalid or changed review input. Never treat its metadata as a landing authorization. The preflight does not yet attest new paths outside the recorded manifest/snapshot, reproduce a lock, or validate compilation or behavior. The manifest has only 16-hex SHA-256 prefixes for the original inputs, not full recorded hashes. The 17 current NEXT pins and five live patch bases use full hashes. Changed reviews require deliberate review and re-pinning; do not mechanically update hashes.

The last run checked 13,196 manifest rows, 85 hand paths, 17 NEXT changes, five live patches, 13,266 proposed writes and 14 deletions. The only reported blocker was `managed-stage-lock-required` for `🌎️hub/Cargo.lock`. The lock is intentionally excluded from proposed outputs and is never accepted from the stale overlay. The script always fails this gate: it cannot certify a later `repo stage lock` result or materialize a native stage. A stage must be formed and its lock settled through `repo stage lock <stage> --stale`, then checked under the managed land workflow. No such stage or lock was created here.

The patch applicator passed a small independent synthetic example and rejected duplicated and stale contexts. This does not substitute for the required compile, types, unit, fixture, and browser validation. Current live changed during review and can change again: rerun immediately before any further action. The latest fifth patch preserves the updated catalog ownership and refusal cleanup; its exact full base and patch are in `overlay-rebase-review-1229.md`.

## Native land and path investigation

The existing `land-stage-r` holds unrelated work and must not be repurposed. In `landChangesetV1`, normal stage data comes from regular entries under `tree/<repository path>`; `treeFiles` ignores symlink entries. Stage-run resolves the stage directory with `realpathSync`. A symlink to a long ticket stage therefore cannot make its physical file paths short or make a linked tree a supported input. Normal native land does not consume an opaque packed source input.

The separate patch-stage reader accepts bounded regular patch and descriptor files, rechecks pre/post images, and is useful for managed stage overlays, but it requires existing physical `✏️s/` paths, refuses source symlinks, has a 16 MiB patch/input bound, and cannot represent new files, deletions, or non-`✏️s/` paths. It cannot represent this complete multi-root overlay. Normal land currently limits a changeset to 512 entries and 32 MiB; the raw overlay differs from live in 2,960 files totaling 35,638,261 bytes before the 14 deletes and final reconciliation. The entire result cannot be sent in a single ordinary changeset.

For this overlay the maximum relative path is 197 Unicode scalar values or 210 UTF-16 code units. Under the existing ticket `land-stage-r/tree` prefix, the maximum physical path would be 317 scalars or 335 UTF-16 units. A short physical stage root could meet 256 for these particular paths (subject to platform root and tool-created suffix lengths), but source copies outside the ticket require a permitted ownership/storage design; a ticket symlink does not change the resolved physical location. UTF-8 byte length was measured separately and is not treated as the user's character rule. A dependency-aware sequence of bounded managed stages and an appropriate short physical storage design remain unresolved. Do not copy, split, land, or run stage locks while the current check is active.

## Compact plan at 12:09 UTC

The refreshed review includes two Plug-in Runtime inspection changes and a backbone-worker archive receipt change ([current-live review](renderer-live-drift-1202.md)). For the worker, reverting only the new receipt argument reconstructs the captured live SHA-256 exactly. The BIM overlay adds the volatile-folder startup message and preserves the new owner data. Preflight found no content blocker other than managed lock generation (`20261229T120938584Z-39280-gzjtlj`).

The plan pins full proposed and live base hashes. SHA-256 `e96fe59a992443323c8f38c648d02e9b5b75bb9863a51ed5efe355260ec09998` covers six stages of 512, 512, 512, 512, 512 and 410 entries. Each stage is below the existing byte limit. The Hub, S root, BIM bridge, and BIM model Cargo locks are excluded from input writes. They are reserved for the managed cumulative lock operation, which may find additional owners. Treat an old plan as invalid after any drift in its reviewed bases.

The compact composer requires an independent exact plan pin and writes only digest-named payloads to a fresh ticket staging directory. Its synthetic tests passed (`20261229T120938584Z-39281-n8rxw5`), covering stable partition, path uniqueness, corrupt proposed bytes, unchanged stage receipts and no physical nested source path. No real stages were materialized. The native compact input, lock closure and all-or-nothing admission have separate managed test gates in [content-object-stage-1229.md](content-object-stage-1229.md).

The composer distinguishes the reviewed plan SHA-256 from the native closure identity. The closure is the SHA-256 of compact UTF-8 JSON carrying ordered stage IDs and their exact path/op/base/after rows, sorted as the native JavaScript reader sorts UTF-16 paths. An independent Bun vector and the Python composer agree (`cd6336c8847b249718e172255830712a70dfa3c13310084ab7f34ed1905edfc6`). The four exact composer fixture tests passed in `20261229T122128825Z-76900-pki6me`. The independent [closure review](compact-closure-independent-review-1229.md) also requires retained live Cargo manifest evidence and the managed native gates before real staging or application.

## Prepared compact inputs at 13:04 UTC

Two attempts to prepare an earlier plan refused new document-load edits before writing files. The [refreshed review](document-load-live-drift-1303.md) precisely carries the same two file-refusal arguments and preserves all other live bytes. The paired fourth-argument declaration in route-and-chrome is present in the exact plan. The refreshed plan SHA-256 is `09076fc98b5c94bbcc95e8550dec151966ab8d7a315dcd066d07c99a2ff7238e`.

At `20261229T130352469Z-98325-3z2hkt`, the recomputed plan was materialized at `🗑️generated/r/01` through `r/06`, as compact **inputs only**. Native changeset loading and base validation then passed on all six `20261229T130416825Z-99375-5ct6ft`. The canonical closure is `67cac98f77df5d3ff91ccf5fc9c912fbf21d8f04185a488dedf7bd0cf1d6271a`, with 2,956 writes and 14 deletions and a maximum physical pathname of 197 UTF-16 units. The native reader found zero live base problems at that check.

| Part | Native changeset receipt SHA-256 |
| --- | --- |
| 01 | `991c0743aedc892d6d2897ebee9f15b92dc6763bdf86a80fea8bc25b5cb5dde8` |
| 02 | `17fcc2b53af8330c4d0d3d84e6143be335f9d3a5f7f47c031e39df1e4e5ede7c` |
| 03 | `7b2d31a0baf2da793b306b2a2275a5c42162968531faaa5addf9eb2c8955d207` |
| 04 | `94e7803f27c8022951e65c36145d3ca666de10f9611634845491fb42f52a080b` |
| 05 | `5aac81fbc5198a8a6795e998ff046526f586ec0fd3e7c78efb91bde81a9fb077` |
| 06 | `6c369f30b94a140acbc99b5c72afebe9cfdc8599a072dac062df34f0a2c4119c` |

No source landing, lock generation, managed dry-run gate, or build was performed. Recheck all bases, ordered parts, closure and installed command after storage and typecheck before issuing a lock. A later source change invalidates this prepared set for application. The earlier plans remain historical evidence only.

## Node tree reconciliation at 13:18 UTC

The [pinned review](node-tree-live-drift-1317.md) preserves the new live activation-binding framing condition alongside the overlay reader watcher. The actual preflight `20261229T131803388Z-37048-670n13` has one expected blocker, managed lock generation, and no drift errors. Its plan SHA-256 is `b2569b60e653d7e632361f2556216ba7a45675ea6669cb3ea783fd67096fe15b`; the five compact-plan tests passed in `20261229T131827918Z-38008-c5v1nm`. The old `r` inputs are stale and were not altered or reissued.

## Scoped task drift at 13:41 UTC

The [document-load review](document-load-live-drift-1339.md) and [program-dispatch review](program-dispatch-live-drift-1339.md) preserve two independently added document-transfer scopes in each file while carrying the reviewed BIM changes. Actual preflight `20261229T134109784Z-92203-avqpgs` found only the expected managed lock requirement and emitted plan SHA-256 `8a2bcda120d3284941ec231a9e70fdd3db4b63c726f58025a1afedc105b20ce3`; five compact-plan tests passed `20261229T134127561Z-92961-cr5319`. The exact full proposed bytes were reconstructed and syntax-transpiled in memory `20261229T134147627Z-93681-prvbao`. The earlier t inputs are stale and were not altered.
