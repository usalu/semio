# Linux Inode Recovery Audit

`repo fleet status --json --origin=g1-m04 --section=workers --lang=en` and `/Volumes/semio-store/v1/origins/g1-m04/ready.json` report workspace attempt 50 waiting on `disk-collecting`: 4,952 free inodes versus 100,000 required under `/home/deck/semio/.cache`. Free bytes are not the limiting resource.

The active readiness record had fresh heartbeats and its progress tail advanced from `Starting collector closure-layers` at 15:40:41 to `Starting collector land-overlays` at 15:41:00 local time. That proves traversal of collector phases, not successful inode reclamation; the refusal still reports the initial inode count. `closure-layers` is the declared graph-inference ledger collector, `repo cache gc --area=graph-inference`. Recovery orders collectors by inode rank, rereads volume facts after each, has a 600-second per-collector timeout and proceeds after failures. The separate signed fleet dry-run `7c64a9e7719a` finished with zero bytes in unit-cache/content-store; it is not the active readiness collector result.

Continue observing the published readiness tail and final refusal or fresh inode count. Do not start another collection while this one runs. No direct repair is justified until the automatic pass finishes and reports its result.

## Follow-up

At 15:53:49 local time the fresh published readiness record remained workspace attempt 50, supervisor PID 2248382, `disk-collecting`, tail `land-overlays`. Its new reading was 2,844 free inodes, 97,156 short; it has declined from the earlier 4,952. The origin directory exposed no current collector completion or inode census; the mirrored workspace log remains from 15:34 and `collect-last.json` is the unrelated fleet dry-run. Fleet worker status listed g1-m04 as the only Linux worker, so no alternate ready Linux worker was visible. The observed records do not identify a safe owned repair or the specific cause of inode consumption. Wait for the active collector outcome or new authoritative evidence; do not overlap cleanup.

## Dependency Partition

The later readiness refusal reports 8 free inodes and census `b/d: 790666 entries`. This is the aggregate dependency cache partition, not a census of a particular generation. The registered paths include `.cache/b/d/m/j` for JavaScript dependency generations and `.cache/b/d/m/bun-cache` for the regenerable Bun package cache, which can use one inode per file.

The automatic inode sweep already declares `dependency-generations` at inode rank 1, implemented by `repo cache gc --area=dependencies`, and a later Bun cache collector. The generation collector retains current, bound, held, process-used and pinned generations, the newest unfinished generation, and fails closed if required pointer, binding, process table or lease evidence is unreadable. It uses exclusive pin leases for retirement. The Bun collector skips when an installer holds its build lease; collectors also proceed on failures or timeouts. These are possible code-backed explanations, not evidence identifying which applied on this host. The observed census cannot distinguish generations from Bun cache.

Fleet remote operation `cache gc` is catalogue-authorized but requires a ready worker, so is unavailable to this unready worker. The separate fleet collector supports unit-cache, content-store, ticket-output, overlays and leaked-images, not dependency generations. No supported direct remote dependency cleanup route has been established while readiness is already collecting. Do not start a parallel scan or collection.

## Completed Automatic Pass

Workspace attempt 50 changed from `disk-collecting` to `disk-short` after remeasuring zero free inodes against 100,000 required. The readiness owner now checks again every minute. After automatic collection had ended, signed dry-run request `1ff67c375d48` ran the three eligible old-artifact classes. It returned zero candidates and zero bytes for overlays, leaked images and stale ticket output. It retained a protected overlay and an open ticket's generated directory. There is no eligible deletion in those classes, and no removal was requested. The recovery output still does not identify which dependency generation or Bun cache subdirectory accounts for the protected inode use.

## Live workspace stage recovered

The schema-validated fleet status and the mounted authoritative readiness record now agree that Linux attempt 50 is working in the workspace stage. The supervisor reports adoption of an existing stage process and a fresh heartbeat. Its latest tail reports project graph verification with 3,735 records and 617 of 625 admitted entries, instead of the earlier inode refusal. This establishes live stage progress. The status has zero ready workers, and Linux has not emitted a Ready receipt or a funded native test attempt. The original managed Linux watcher remains live under PID 44150.

## Inode collection resumed and memory diagnostics corrected

The later readiness row briefly returned to native admission and reported 8,834 MB available against a 1,267 MB floor using the generic low-memory message. A separate warden sample recorded a swap-headroom hold. The samples were taken at different times, so the exact reason for that older readiness row cannot be recovered. The current readiness record subsequently moved back to workspace inode collection with 70,650 free and 100,000 required. The preserved collector tail did not attribute the earlier increase and contained no net gain. The normal bounded sweep is still responsible for eligible cleanup.

Readiness now carries the actual warden result from its production memory sampling port to the localized status message. Floor waits and warden holds have distinct text, and admission policy is unchanged. The new regression reproduced the misleading above-floor message before the change. The repository test tool resolved the independent Python oracle and all six early-admission tests passed with 36 assertions. The Linux worker still needs to finish readiness and run its signed native acceptance.

The main readiness suite also passed 59 tests and 604 assertions locally, including schema validation of mirrored status. The active Linux supervisor was left running.

## Fresh Signed Preview After the Dependency Refusal

Linux readiness attempt 57 returned to its explicit inode refusal after the intervening Warden hold. It measured 66,638 free against a 142,215-inode dependency-stage floor. The stage record showed a timed wait rather than active collection. Submitted fresh signed dry-run request `a73dae649467` to g1-m04 for unit cache, content store, stale ticket output, overlays and leaked images. The request names only worker-owned closed collector classes. It makes no filesystem changes and still needs its worker result.

The Linux worker completed all five preview classes under observed PID 3418405 in 5.062 seconds. It reported zero eligible candidates and zero reclaimable bytes in every class. It retained an open Puzzle ticket output directory and a protected source overlay. No deletion was issued. The signed classes do not include dependency generations, so this result rules out the five previewed classes only.

The next worker-owned inode sweep emitted collector-specific measurements. Dependency generations moved from 65,759 to 65,761 free inodes. Cargo incremental collection left 65,761 unchanged. After tool generation collection the reading was 65,616 against the 142,215 floor. These are partition measurements during each collector and include concurrent filesystem activity. The earlier dependency-stage failure had recorded a missing expected React symlink target. The fresh stage has not passed inode admission to retest that binding.

The live sweep moved through compile-cache and image-slack collection and reached the Bun cache collector. The replica-store class was skipped because compaction belongs to the group server. The last observed inode reading was 65,565. The Linux owner is still collecting, so no additional sweep or deletion was issued.
The Bun cache collector subsequently reported 65,565 free inodes both before and after the pass. It did not raise the observed reading.
The finished sweep left the dependency stage 76,650 inodes short. Its current census reported Inode holder b/d: 690399 entries.; Inode holder b/r: 428369 entries.; Inode holder b/t: 177477 entries.; Inode holder f/owner-pool-closures: 49665 entries.; Inode holder f/sa: 18640 entries.; Inode holder f/lost: 14836 entries.; Inode holder b/g: 10653 entries.; Inode holder f/code: 7644 entries.

## Tools-stage retry returned to inode collection

The active Linux tools operation reached the teaching dependency install and its owned execution then settled through SIGTERM. The worker’s failure-time disk facts reported 104,164 MB free but only 7,743 inodes. The readiness supervisor published a typed `disk-collecting` wait for 458,446 inodes on the next tools attempt. Collector progress later recorded 74,547 free, leaving 383,899 against that stated floor, and moved to compile caches. The refusal text still quoted the starting sample, so the two counts describe different points in the same recovery.

No duplicate collection was started. This worker has not claimed Ready. The signed acceptance watchers remain live and have not dispatched to it.

The fleet timing ledger confirms the new tools threshold was derived from a guarded run on the same origin, stage, source digest and device. It started with 222,221 free inodes and the guard measured 7,998 against a 15,000 floor. The stage consumed 214,223 net inodes. The existing reserve factor doubles consumed growth plus the floor, yielding exactly 458,446. The worker’s separate 7,743 failure-time observation is a later sample. This establishes that the threshold came from the adaptive guard witness.

A later pass reported 205,422 free inodes before the compile-cache collector. That is 130,875 more than the earlier 74,547 sample and still 253,024 below the stage threshold. The existing supervisor continues collecting.

The full owned recovery pass ended with the typed `disk-short` wait, 210,790 free inodes and 247,656 still needed. The remaining census includes 638,791 entries under dependencies and 328,822 under the Rust store. Entry counts cannot establish ownership, link counts or reclamation eligibility. After the local recovery pass settled, a new signed dry-run asked the worker whether its closed collection classes had acquired any safely reclaimable candidates.

The signed preview `44c376b83e16` received a typed busy refusal because the worker was already restarting its own collection. It ran zero classes and removed zero bytes. This is a mutually exclusive owner refusal, not a new reclaimability verdict. No second request was submitted.


## Signed collection preview settled · 07:53 CET

After g1-m04 returned to `disk-short`, the worker accepted and completed signed dry-run `5934ae566e44`. All five requested collectors reported zero reclaimable items and bytes. The preview preserved one open ticket output and one protected source overlay. This settles the earlier busy observation for the supported signed classes. The tools stage was recently 258,817 inodes short, and the Linux Process watcher still has no dispatched test. The next recovery must come from the worker’s separately owned storage collectors or additional inode capacity.
