# Remaining Host Storage Audit

Point-in-time `du` and `st_blocks` observations on 2026-12-05, in bytes; they are allocated-block estimates, not unique APFS extent counts. Live writers and image mounts mean none of the following is an approved deletion roster.

| Owner/path | Observed allocation | Custody |
| --- | ---: | --- |
| Ticket `watch-graph-release/exec-proof.sparseimage` | 29,238,296,576 | Live mounted proof image and nested guest mounts; preserve source and receipts. |
| Ticket `entry/debug` | about 16,006,549,504 | Shared Cargo profile, including active/soon-needed target. Cold guarded incrementals separately retired. |
| `.cache/b/d/fixed.dmg` | 11,847,503,872 | Mounted managed dependency image; root node_modules is bound to this live owner. Its guest used approximately 9.07 GB, but the apparent gap is not a measured safe compaction result. |
| `.cache/b/r/fixed.dmg` | 7,735,779,328 | Mounted shared Rust store; preserve active cache and writers. |
| Ticket `cs` | 6,872,129,536 | Unique-inode sum of frozen subjects; older large candidates are referenced by maintained tests or qualification receipts. |
| `.cache/b/t/fixed.dmg` | 2,947,887,104 | Mounted runtime store, including the active Bun dependency. |
| `.cache/b/g/fixed.dmg` | 2,839,543,808 | Mounted managed graph store; preserve live state. |
| Ticket `linux-guest` | 1,993,846,784 | Guest inputs, cached immutable archive witnesses and qualification initrds; preserve specific retained receipts and in-use artifacts. |
| Ticket `cargo-home/registry` | 844,161,024 | Registry/toolchain inputs for current offline builds; not a proven unused duplicate. |
| Ticket `windows-link/llvm-mingw-20261202-ucrt-macos-universal` | 618,213,376 | Extracted reproducible cross compiler; preserve current Windows toolchain. |

`du` through a mounted image can count the image backing and the guest tree separately. Nested virtual free space is not additional host APFS headroom. Detach/compaction of the dependency image could theoretically address part of its allocation gap, but only its registered owner can prove all active users and nested mounts are clear and take an offline maintenance window; no compaction or detach was attempted.

A narrower confirmed duplicate is `🗑️generated/devcontainer-base/rootfs.cpio.gz` and `🗑️generated/linux-guest/archive/3003000ac597e8d23274d62a7f841b7d8412658bbdaa5a471980946393d31f8b`: each 281,247,744 allocated bytes, distinct inodes, nlink one, identical SHA-256 equal to the latter filename, and no open reader in a point-in-time lsof. The named inputs have different permission modes (0644 and 0444), so a same-inode replacement would change metadata. They were preserved; this is far below 2–3 GiB.

Transparent `ditto --hfsCompression` on a private copy of an old 130,471,616-byte executable preserved hash, code signature and execution but did not change its 130,473,984-byte allocation. A scan of maintained ticket scripts/reports and generated route/accepted JSON found all 18 uncompressed, single-link, >70 MB frozen CLI subjects older than one hour referenced; none met the requested unreferenced archival criteria. Existing older snapshots already consume about 34 MB physical each. No frozen subject was archived or removed, and no unverified net gain is claimed.

## Private image maintenance

After root authorization and both active lane owners cleared, the existing owner drivers checked mounts, physical image identities, lsof holders and witnesses, then detached without force, compacted offline and restored the exact mount topology. Input-proof retained UUID, inode, case-sensitive filesystem, owner setting and three witness hashes; allocated backing decreased by 1,417,216 bytes. Exec-proof and its four nested images retained their five UUID/inode/owner tuples and five witness hashes; its backing recovered zero bytes. Host available space at exec-proof completion was 2,020,171,776 bytes. The parent had only the four expected nested disk-image backing holders before the ordered detach. Evidence is under `🗑️generated/routes/{input-proof,exec-proof}-latest-compaction.log`. All mounts were returned to their owners. No production image was detached.

## Guarded frozen executable deduplication

Ten older Cargo `entry/debug/deps/repo-*` outputs were full-SHA matched to distinct ticket-frozen executables; all ten retained their fingerprints. After root authorization and entry clearance, `dedup-cargo-frozen-binaries.py --apply` took all three target locks nonblocking, checked for open readers, compared SHA-256, mode, owner/group, mtime, flags, extended attributes and ACLs, and verified code signatures and version execution before replacing the Cargo path atomically by a hardlink to the identical frozen inode. Six pairs passed all guards and post-replacement SHA, signature and execution checks; four were skipped. Exact paths, hashes and before/after free samples are in `🗑️generated/routes/deps-frozen-dedup.json`. The original six paths reported 792,453,120 allocated bytes but actual APFS available rose only 198,651,904 bytes, from 4,556,697,600 to 4,755,349,504 while other host activity continued. Both absolute paths and fingerprints remain. A private pinned-nightly Cargo rebuild experiment separately showed its old hardlinked compiled output retained its old inode and bytes while the replacement received a new inode; this is observed behavior for that tested route, not a general guarantee for arbitrary external writers.

## Emergency incremental retirement

At root direction after available space fell below one GiB, `retire-idle-incremental-emergency.py --apply` excluded CLI, ledger, outcome, disk, dashboard, scheduler, capacity, workspace, schema and build-unit domains and sessions modified within an hour. Under profile and session locks and after lsof checks, it retired 326 older regenerable sessions, including old sole sessions, while preserving all dependencies, fingerprints and executables. `🗑️generated/routes/emergency-incremental-retirement.json` records exact paths. Available space rose 934,391,808 to 3,197,050,880 bytes, a measured gain of 2,262,659,072; summed exclusive-link allocation was 2,249,773,056 bytes. This intentionally trades future incremental rebuild time for capacity.
