# Managed Checkout Cancellation

Bun PID 30098 owned the incomplete checkout stage from run `20261216T101413393Z-30095-u1py7q`. The native tool parent killed its process group after a 5.022-second grace period. A scoped checkout change now lets cancellation interrupt copy hashing and prevents an aborted preflight from creating another stage. Cleanup after forced termination still uses the existing dead-stage prune.

## Ownership and incident evidence

The ticket's `private-frozen-release.ts` calls `prepareFrozenRepoReleaseCutV1` in the Repo MCP release owner. Its `checkout.ts` passes the issued resource control's abort signal into `captureCheckoutSnapshotV1`. The process module owns the physical `.t<PID>-<random>` checkout prefix, creates it inside `captureCheckoutSnapshotOwnedV1`, and awaits `removeTreeV1(stage)` in its finalizer. Churn observation waits for all already-started batch operations before propagating an error.

The run's last copy event recorded 184,320 files and 1,769 MiB. It printed the child script envelope's SIGTERM notice, which allowed up to 10 seconds, and the outer run ended with signal 2 and exit 130. The native stop journal gives the effective timeline.

| Epoch milliseconds | Sender | Target | Event |
| --- | --- | --- | --- |
| 1797416279816 | 30095 | group -30098 | SIGTERM forwarded after parent interrupt |
| 1797416284838 | 30095 | group -30098 | SIGKILL after interrupt grace |
| 1797416284902 | 30095 | run receipt | Exit 130 recorded |

Read-only journal verification was run `20261216T102429694Z-55668-9vj9gp`. In the native process termination owner, `drive_tool` forwards the signal, waits its own configured grace and then kills the group. The evidence cannot distinguish time spent draining the copy batch from time spent in recursive deletion. A subsequent checkout prune recognizes the dead stage from the owner PID encoded in this prefix, independent of any complete snapshot receipt. Recovery of this incident's physical stage was handled separately.

## Scoped correction

Source copy already checks cancellation at the entry boundary. It previously hashed newly copied bytes without forwarding the signal, despite the hashing API accepting it for buffered and streaming reads. Capture also created the staging directory without a fresh cancellation check after the pruning await. The correction passes the capture signal into hashing, checks before stage creation following pruning, and checks before publishing progress or consuming the copied entry. The current copy syscall can finish in flight. All started copy work is still awaited before stage deletion.

The neutral `copy-cancellation.json` fixture injects cancellation at the first cooperative checkpoint after the input exists in the physical stage. The expected result preserves the original cancellation, skips the after-copy consumer and leaves neither a private stage nor a published generation. Bun runs the actual capture and a SQLite query independently checks the terminal event and directory projection. The original source produced an unexpected after-copy consumption event in red run `20261216T102328578Z-53399-8uyam0`. The patched owner passed in `20261216T102344217Z-53790-7p952s` with 1 test and 4 assertions. The fixture forced its base into ticket scratch and removed it. No compiler, release capture or host-stage mutation ran for this correction.

## Reachability under disk pressure

The heavy build watermark wait runs before `recoverBuildDiskV1` and before any capture. A refusal at that wait therefore prevents the build from reaching its own checkout prune. The native Warden's watermark collector invokes `repo cache gc ...` through the verified dispatcher. The GC command's `source-snapshots` scope uses the ledger and snapshot lanes. Its inode-specific branch calls `snapshotPruneInodesV1` on the lane store, which is distinct from the checkout cuts store. Its ordinary machine bounds sweep unrelated owner-pool and temporary staging paths. These routes provide no direct checkout-stage sweep.

The separate `realDiskWritersV1` source-snapshots collector does call `pruneCheckoutSnapshotsV1` if it is running a write-enabled recovery with remaining byte need, the lane is on the pressured backing, and lane retirement has not met the target. It keeps recent/held cuts and starts cut-stage scanning before applying complete-cut retention. That callback has no guarantee of running for a particular canceled stage. Relevant source is `🌡️host-capacity/💽️disk/🟦️.ts:21–35,50–56`, `🧹️disk-watermark/🔌️real/🟦️.ts:182–194`, `🧹️disk-recovery/🔌️real/🟦️.ts:264–280`, and the checkout owner's `pruneCheckoutBaseV1`.

The Repo-owned checkout snapshot script has an explicit prune action independent of a build or a fresh capture. The argument-free usage probe reached it in `20261216T102651900Z-61693-hr8ega`. The actual mutating command was not run.

```sh
repo tools exec --light bun -- './🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/📜️script.ts' prune --workspace=/Users/ueli/Documents/semio --keep=<comma-separated-cut-ids>
```

This command sweeps every dead `.t*` stage at the current base and retired snapshot locations, and may prune complete unheld cuts according to normal retention. A held valid generation is protected by the holder and generation lease checks. Keep IDs protect named complete cuts in the current base. A live or reused stage PID blocks removal. The returned list enumerates retired complete generations and does not enumerate swept stages, so a physical path absence check is required to verify a particular stage. No stage-ID-only first-party action was found. An immediate guarantee after SIGKILL would require a surviving owner with the exact stage identity or a supervisor handoff to checkout-owned recovery.
