# Waits that end a long run

28 December 2026, by reading. Reports: g1-m18-982, g1-m18-1173, g1-m15-413 and its duplicates (m10-874, m14-675, m11-764, m22-114, m15-456, m17-363, m20-537, m11-688, m16-397, server-13).

## What each report really is

| Report | Date | Cause | State |
|---|---|---|---|
| g1-m15-413 and its ten duplicates | 23 to 24 December | Services booked far more than they used, so others waited | Repaired on live since 24 December (booking follows the use plus 128 MB). To be confirmed by a reporter |
| g1-m18-982 | 26 December | 2,112 MB asked, about 1.2 GB really available on a Mac with 16 GB and twelve AI sessions | Real shortage; light MCP front (remote-cache-exec) gives several GB back |
| g1-m18-1173 | 27 December | `repo test-file` ends with 75 after 300 s: it waits for a tool build of 2 GB | `🏛️sealed`: `deferAfterMilliseconds` 300000; wanted: go on with the last good tools |
| release run of 69 minutes (raster, 26 December) | 26 December | repeated by itself after the 120 s, then waited for room on the compiler volume and was cancelled by hand | see below; not a fault of the 120 s |

## The 120 seconds

`Policy.bounds.tempfailMilliseconds` = 120000 (`🏗️native-build/🎟️admission/🧬️schema/🔣️.json:95`, Rust twin `🦀️.rs:510`). It is on purpose: a waiting compiler wrapper holds unit locks of its Cargo, another build may need them, so after 120 s it ends with the status 75 and the mark `[admission-tempfail]`, and the CALLER must run the invocation again; finished units are kept in the cache. Such a repeat exists: `repo cargo` (by the docstring at `🦀️.rs:511`) and, for the native build, `🎟️admission/🔁️tempfail/🟦️.ts` (`retryArtifactCompilerTempfailV1`, "entered again by the progress policy"), recognised only by two error keys.

**Answered 28 December, 02:45: the release run did NOT end because of the 120 s.** This file said so before; that was wrong. The ticket of 26 December (`RASTER-PLUGIN-END-TO-END/raster-release-verification-2026-12-26.md`, lines 140 and 142) says: the pass ended at the limit after 69 minutes with 822 finished units, the run began another pass by itself, that one waited for room on the compiler volume (3.41 GiB free, 4 GiB asked), and the agent working there cancelled it to try again with a larger grant.

- Both release routes of a plugin go through the repeat (`🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts:372` and `:485`); by reading.
- The repeat has no limit of runs or time; without progress only the pause grows (5 to 30 s). Tested: 200 repeats without progress, then success.
- The error is recognised through its chain of causes; by reading. If another stage or job fails in the same pass, the run ends, and rightly so.

**The wait that can really end a run:** room on the compiler volume, at most 30 minutes (`maximumMilliseconds` 1800000), then a plain error the repeat does not know; by reading. `compiler-volume-clears-before-waiting-stage` of another session clears superseded folders before that wait, so nothing is built beside it here.

**Small things left, no hurry:** the notice of the repeat names neither the unit nor the holder; two comments still say the repeat stops after some runs without progress.

## Wanted

A run that has finished units never ends because one step had to wait. It says for what and for whom it waits, goes on as long as there is progress anywhere on the machine, and names the holder when there is none.
