# Sealed Selective Promotion Audit

## Finding

There is no supported explicit selective promotion of just the door and task kernel in the current launcher. In build/🏛️sealed/🚦️trampoline/🟦️.ts:59–62, SEMIO_REPO_SEAL=promote unconditionally sets allKernels to every declared kernel regardless of command arguments, then calls promoteVerifiedV1 with that list. Verification stages the door and every listed kernel before committing (build/🏛️sealed/✅️verification/🏃️promote/🟦️.ts). Do not invoke promotion while the full stage is unsafe.

The supported sealed-mode command route selects one kernel for an ordinary non-utility repo verb. It may automatically promote the door and selected kernel when a snapshot is missing or drift policy calls for promotion and may retry to repair a partition; it executes the requested command and is not an explicit selective-promotion command. Utility verbs, and top-level test or build, select all kernels. Inherited partition pins can reuse an existing coherent group; the selected group may fall back to the last coherent group. This path does not guarantee that the changed live patch is loaded or cap physical cost. The task kernel is build/⌨️command/🏃️task/🟦️.ts. The live policy allows only sealed and promote modes; the README describes a stale live-mode option and must not override current policy.

## Physical Cost

Read-only current pointer metadata showed door snapshot 51,481,014 bytes (3,648 files), task snapshot 51,953,757 bytes (3,621 files), each with two previous snapshots. Two changed snapshots alone imply about 103.4 MB decimal of new payload before loaders, receipts, atomic-write overhead, staging, caches, or Rust build effects. Ten current snapshot payloads together are roughly 519 MB before previous copies. Actual growth depends on content reuse and filesystem behavior, so neither number is a reliable upper bound. Policy maximumBytes 536,870,912 is a retained-store collection budget, not a reservation or peak bound; current/previous/leased and pinned objects are protected (build/🏛️sealed/📤️promotion/🟦️.ts:180–196). Candidates are serialized, load checked, staged with leases, and published before pointer commit (same file:251–281). README reports capture may use several hundred MB on a loaded host; that is historical evidence, not a measured disk upper bound.

Audit did not invoke promotion or modify launcher state intentionally. Every inspection used the requested sealed repo light tool front door.

## Local scoped verification attempt

An owned read-only inventory counted 10 sealed entries. Per-entry and partition-group references together protected all 3,503,357,952 allocated bytes of snapshots and receipts. No age or budget candidate was unreferenced. There is one internal physical disk, and the mounted writable cache images are backed by that same disk.

The ticket runner invokes the existing verified promotion API for the door and the exact recovery command’s task kernel. It retains candidate parsing and boot checks, coherent group publication, rollback, and a managed memory reservation. The first attempt was admitted and began with 738,934,784 bytes free. It cancelled during the task kernel’s load check after global disk space fell to 257,007,616 bytes, and exited 1 with both pre-run pointers intact. The blocked record was transient and does not prevent an identical-source retry. The already-installed door (bc49f87db15a) contains the recovery selector. The task pointer (4f215db4fc3b) still lacks it. The next scoped attempt bases its soft disk cushion on the current snapshot sizes, with existing admission and per-stage checks. Evidence: pdf-sealed-retention-plan-1211.log and pdf-reclaim-scoped-promotion-1211.log.

The scoped retry was admitted after 93 seconds in the memory scheduler. At startup only 190 MiB was available, below its measured two-entry staging footprint and disk cushion. It refused before entering the promoter and exited 1. No further promotion was started under that condition. Evidence: pdf-reclaim-scoped-promotion-retry-1211.log.

At the final check the host was below 200 MiB free and the earlier editor preview returned HTTP 200. A fresh fleet doctor request received no worker because the cache health endpoint was unreachable. A 4 MiB same-volume synthetic copy through macOS transparent compression preserved bytes but allocated the same number of blocks. The actual component custody was left intact. The task kernel promotion, live image reclaim, fresh browser reopen, connected peers and export remain pending.

## Lossless local artifact storage

Six December 9 r79 logs in `🗑️generated/acc-r79` were converted to individual `.log.gz` archives. No exact-file holders were found. Each archive was decompressed and verified against the original SHA-256 before retiring its plain copy, reclaiming 58,654,720 allocated bytes. `pdf-r79-archive-1211.log` records all six names and hashes.

The expanded Stdio and Space compiler copies under `🗑️generated/prerequisites-custody-LU4pBk` are now stored as `semio_hub_stdio_component.wasm.gz` and `semio_hub_space_component.wasm.gz`. The complete compiler receipt and its earlier partial record remain in that directory. The tool verified exact size and SHA-256 against the compiler receipt, verified the archive again with system gzip, and checked that no process held either raw file before retiring the expanded copies. The archives occupy 71,888,896 allocated bytes and preserve all 408,876,442 raw bytes. Reclaimed allocated space was 336,994,304 bytes. A separate synthetic round trip passed for both component names and the actual archives were reverified after storage.

The connected activation harness reads the verified gzip prerequisites directly. The store-prerequisite-custody.ts restore command remains available for operations that specifically require the expanded filenames. Restore streams the archives, verifies size and SHA-256, and recreates the exact component filenames without replacing a present file. Generated records: pdf-prerequisite-archive-measure-1211.log and pdf-prerequisite-archive-1211.log.

The revised promotion budget counted only drifted candidate snapshots plus one snapshot of reserve. The first attempt with that budget reached the door stage and hit an actual ENOSPC. Both previous pointers remained, and the scoped process exited 1. Its log is pdf-reclaim-scoped-promotion-budgeted-1211.log. The lossless storage recovery increased observed physical headroom to 492 MiB, so a new guarded attempt was started in session 27649 (pdf-reclaim-scoped-promotion-archive-1211.log).

## Sealed recovery published and catalog restarted

The promotion after lossless storage recovery exited 0. Ordinary startup refreshed the door to `a3e2b3775e1c`, and the scoped verified API published the task kernel `b55f3a2eafbf` in the matching partition. At the scoped start there were 406,241,280 free bytes, with a matching door tree and only the task candidate required. The end reported 354,418,688 free bytes. Independent SHA-256 checks matched four live recovery inputs across the door/task receipts, including the snapshot door, strict selector, owner pressure guard and automatic collector. The scoped promotion booted and published those snapshots. It did not itself run an image reclaim.

The normal `@semio-tech/s-dev-composition:generate` target started in session 42286. Evidence is `🗑️generated/pdf-catalog-after-recovery-promotion-1211.log`. Monitor the same handle before considering a new launch.

## Catalog retry terminal result

The sealed catalog owner captured 185,524 source entries, then entered automatic disk recovery. The Rust child in run `20261210T210910279Z-8324-0absz5` admitted and reached the native owner. Its structured response was `skipped/reclaim-failed`, proving the earlier cold-digest admission failure no longer prevents the native action. The receipt does not identify which native substep failed. The dependencies child admitted and returned `skipped/lease-timeout`. Image-slack recovered zero bytes in total, and the later Bun cache collector reported 10.95 MiB recovered.

The catalog session 42286 exited 1 before generation. The final gate reported 172.91 MiB free against the 1.5 GiB cushion. No new catalog or corrected PDF component was generated. The protected prerequisite files remain available as verified archives for direct connected activation. See [the image reclaim evidence](ONLINE-RUST-RECLAIM-REVIEW.md) and [the uploader custody review](UPLOADER-RECOVERY-PARK-REVIEW.md).

## Actual archive strip

The managed command allocated a 768 MB grant and passed each actual archived component through the same stripping CLI the activation harness now uses. Both SHA-256 and exact sizes matched the compiler receipt before stripping. Output was discarded for this check, leaving the verified archives and receipts as the only files in the custody directory. Space was 162,116,112 bytes before and 162,115,871 after stripping. Stdio was 246,760,330 before and 246,760,089 after. Evidence: pdf-actual-archive-strip-1211.log. Full activation still needs space for one stripped component alongside transpiler outputs. The harness removes each stripped component immediately after that component is transpiled.
