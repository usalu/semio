# Worker faults, round 8 (2026-12-19 21:00 CET, coordinator generation 0f2452f9)

Details per fault: `worker-faults-round8-2-inactive-image.md`, `worker-faults-round8-3-exit143.md`, `worker-faults-round8-4-loop-not-running.md`.

## 1. g1-m16: "The dependencies image cannot hold one more generation: 1768 MiB needed, 1601 MiB free"
- Evidence (m16 `ready-log-native-failed.txt`): first attempt `reclaiming` -> `kept 6` -> `retained` (consumer 2, current 6, provider 1, reader 6; the six reader pins are one process, pid 65417) -> `refused`. The image was really full: 15 generations of about 1.7 GiB (6 current + 9 held) plus the package cache and python runtime inside 36 GiB. Nothing unpinned was left to remove, so the collector was right to stop.
- The long-term design was already in the tree (`🪴️image-growth`, `concurrentGrowthV1`, schema `admission.growth`): the geometry of the dependencies image is declared, so growth is derived from the measured need (pointer-recorded generation size plus the 115 percent margin) and happens in whole declared 4 GiB steps, never above the declared 48 GiB maximum, only while the host keeps its free-disk floor, under the whole-image maintenance queued behind readers. The same log shows it working on the next attempt: `growing` 36864 -> 40960 MiB, `grown`, and m16 is now past native (`dependencies 3/6`).
- Why not "retire stale pins": a pin is an SQLite file lock that the operating system releases when its holder dies, so a dead holder cannot keep one; the six reader pins belong to a live process and are legitimate. Forcing them would remove generations under a running reader. Growth is the safe answer, the collector stays the first answer (reclaim before refuse, grow before refuse, then refuse with the retained list).
- Gap found and fixed: the pre-graph dependency sync of `repo` (`🏗️build/📜️script.ts`, `hub:pregraph-dependencies`) still used the plain storage, so a full image refused there instead of growing. It now uses `withGrowableJavascriptDependencyStorageV1`.
- Test: `🪴️image-growth/🧪️tests/🟦️.ts` gains a wiring law (every synchronizing caller goes through the growable storage; 3 pass); `growth.test.ts` 3 pass, `retention.test.ts` 2 pass, `budget.test.ts` 2 pass.
- Blocker g1-m16-323 resolved.

## 2. g1-m21: `existing-native-image-inactive`
Existing-only openers observed attached images only; a detached verified parent image at `~/.l/3f08/x/p` was refused forever. `openNativeExistingRemountingV1` now remounts a verified inactive image through the maintenance open and reopens strictly; absent images and other refusals propagate. Tests 3 pass (vectors checked against an SQL oracle). Blocker g1-m21-6 stays open (different sighting class, nothing proven on the worker before it adopts the code).

## 3. g1-m20: exit status 143
SIGTERM sent by the readiness supervisor's own stage stop (stall window at 18:03Z; `lastFailure` code `interrupted`), not by the memory warden (calm, no hold) and not a code fault. The class `interrupted` (like exit 75: transient, short back-off, ignored by the blocker report) did not match a wrapper that exits 1 with the install refusal 143 inside, and no stop sender was named. Fixed through the schema `externalStopPatterns` and the ready supervisor; the failure summary now names the sender in both languages. Tests: external-stop 3 pass, stop-sender 10 pass. No blocker existed to resolve.

## 4. "the readiness record has expired"
m01 and m04: replica alive, loop not running. m05: replica exhausted. m18: replica stuck `starting`. m08 and m12: mesh silent. m03: recovered. `why-not-ready` now reports `detail-record-loop-stopped` or `detail-record-machine-silent` (en/de, ages in minutes). Tests 10 pass. The Rust twin was edited but not compiled.

## Open
- Why the healer does not restart the loops of m01 and m04 is not established.
- Rust twin of why-not-ready not compiled; no worker run for faults 2 and 3 until the next promotion.
