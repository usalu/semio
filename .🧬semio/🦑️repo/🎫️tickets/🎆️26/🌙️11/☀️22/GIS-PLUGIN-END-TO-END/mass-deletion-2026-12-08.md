# Mass Deletion of Source Files on December 8 at 08:06 CET

## What Happened

At about 08:06–08:07 CET, source files across `✏️s` vanished from the shared live tree. The deletion propagated to every machine through the replica. Most of the affected directories still exist, so the files were not moved; they were deleted. No ticket in `🎫️tickets/🎆️26/🌙️12/` claims the change.

Two examples:
- `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/` lost its `🦀️.rs`, `🟦️.ts`, `🔣️.json`, tests and schema. Its subdirectories remained.
- `✏️s/🧑‍💻dev/🧩️catalog/📦️packages/🟦️typescript/` (the `@semio-tech/s-dev-catalog-ts` package) lost everything except `node_modules`. The Hub's `🗃️bootstrap-bundle` still imports it, so `dev hub` could not start. Every `SEMIO_REPO_SEAL=promote` also failed, on `ENOENT ✏️s/🧑‍💻dev/🧩️catalog/📣️publication`.
- The stdio `📼️avi` crate lost `📦️packages/🦀️rust`, while `🌎️hub/Cargo.toml`, `🧿️semio/Cargo.toml` and the remodel `Cargo.toml` still depend on it. Every Hub Cargo plan failed with "failed to load manifest".

The most affected areas were stdio (about 1,800 files in the first estimate), note, space, sourcing, the fem and spatial-kernel modules, and dev compositions and variants.

## Restoration

| Step | Source | Files | Rule |
|---|---|---|---|
| 1 | Retained cut `f348beb672ca` (Dec 7 12:20) | 129 | `✏️s/🧑‍💻dev/🧩️catalog` only, `rsync --ignore-existing` |
| 2 | Snapshot lane `~/.l/3f08/s/compile-health` (Dec 8 02:57), falling back to the cut | 16,414 | The file is missing live, and its nearest surviving ancestor was modified at 08:05–08:09 or is a directory touched by this restore |

No existing file was overwritten. Every restored path is listed in `🗑️generated/mass-deletion-restore.txt`, which records the source lane and the path.

## Caveats

- Step 2's ancestor rule also covers files that peers may have removed on purpose between 02:57 and 08:05. A content check found that only 348 of 13,163 restored files larger than 200 bytes have identical content elsewhere in the live tree. Those 348 are shared template or generated schema files (`🔗️.graphql`, viewer config schema), not moves. Nearly all restored files were therefore deleted outright, not relocated.
- A restored file has its 02:57 content. Any edits a peer made to it between 02:57 and 08:06 are lost, because they were deleted together with the file.
- If a peer intentionally retired one of these trees, they can delete it again, and should update its consumers (the Hub catalog import and the avi workspace members) in the same change.
