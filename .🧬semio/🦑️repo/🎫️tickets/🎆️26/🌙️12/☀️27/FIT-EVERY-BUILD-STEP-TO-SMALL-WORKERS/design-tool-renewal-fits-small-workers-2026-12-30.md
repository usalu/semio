# 🔁️ The renewal of the repo tools must fit a busy 16 GB Mac (30 December, 07:45)

**In short:** the renewal asks for 2,048 MB where it needs about 750. On g1-m10 and g1-m15 those 2,048 MB never come, so both run without new landings. Not built yet; place in the order: main session.

**Reported by worker-readiness (07:35):** last renewal g1-m10 00:30, g1-m15 04:34. m15's best moment leaves about 1,270 MB. A waiting renewal lives in the build-agent; when that restarts (m10: 33 times), the wait begins anew.

**Measured on the hub** (`host-capacity/estimates.json`, 16 samples each):
| Class | From, to | Peak: median, highest |
|---|---|---|
| publication in sections (`tooling-publication-segmented`) | 30 Dec, 05:27 to 07:25 | 738, 795 MB |
| publication, other runs (`tooling-publication`) | 29 to 30 Dec | 157, 1,004 MB |
| check (`tooling-check`) | 29 to 30 Dec | 134, 342 MB |
| before the repair of 28 December (`-stopped`) | 28 Dec, until 05:16 | 3,569, 4,049 MB |

**Read** (`🏛️sealed/🔣️.json`, `🔁️promoter/🎟️capacity/🟦️.ts` 84 to 97, `🚦️trampoline/🌡️background`): a run of its own may go in sections of 1,024 MB (floor 768). A run inside another booking demands `stageMegabytes` = 2,048 and refuses less. That number is older than the repair of 28 December.

**Plan**
1. A renewal inside another booking goes in sections too and asks for one section (1,024 MB), not for the whole.
2. The waiting request survives a restart of the build-agent, or is taken up by the next one with its old place.
3. `stageMegabytes` follows the measured peak plus a margin instead of a fixed number.

**Not known:** the peak on a worker (all samples are from the hub); whether the step BEFORE the publication (laying out the sources) has a peak of its own that no class records. To be measured first, on a machine outside the DANGER list.

## Agreed with worker-readiness (07:42)
- `old-tools-finding-stage` (theirs) comes first: it publishes `v1/origins/<machine>/promoted.json` with the last renewal, its version and since when changes wait; touches 🛫️flight and 👷️worker of checkout-test. Tell them before touching those two.
- My change in 🏛️sealed hands over two facts at the end of a renewal; they add them to that record, which is closed. **Tell them the exact names and values first.** Proposal: `peakMegabytes` (whole number, at least 0) and `end` (one of `done`, `refused`, `waited-out`, `host-restarted`, `failed`) with `endedAtMs`.

## Built, 30 December

Stage `~/.local/share/semio/tool-renewal-fits-small-workers-stage` (not landed). Red check: `tool-renewal-fits-small-workers-red-stage` (only the new test over live's code). Land with `old-tools-finding-stage` of worker-readiness.

### The catch (read)
The **live checkout** decides, so the cure reaches m10 and m15 by file sync, without a restart. Chain: `👷️worker/🟦️.ts:309` spawns `repo test-file` with `SEMIO_REPO_SEAL=promote`; the native `repo` steps aside for that mode (`repo-cli/🚪️entrypoint/🦀️.rs:510`) and runs the checkout's `🚪️door/📜️script.ts`, which imports the live `🚦️trampoline` (line 33) and `🏛️sealed/🟦️.ts` (policy JSON imported at line 7); the trampoline imports the live `🔁️promoter/🎟️capacity` (lines 160, 203). The group refresh is spawned from the same live file (`🧲️group/🟦️.ts:78`). No restart of a service is needed: every renewal is a new process.

### Corrections to the text above
- **Read:** 2,048 MB is not a fixed number in a run of its own. The unmeasured size was 1,536 MB.
- **Inferred** (the workers' stores were not read): 2,048 comes from stored `tooling-publication-stopped` peaks of 3 to 4 GB. They were never forgotten: the newest 16 of a class governed, and no new stop pushed them out; the cap turned them into 2,048.
- **Read:** the worker's own call (promote mode, not phased) already had the 1,024 MB rung. The logged "256, then 2,048" is the phased path (sealed starts, group refresh), where `grow` had removed the smaller rung. The target of an upgrade is fixed when the reservation is made, so a smaller size needs a new reservation.
- **Read:** the background admission asked at once for 2 x 2,048 = 4,096 MB; the status-triggered refresh for 2,048.

### What the stage does
- Size: without a completed full publication one section (`publication.segmentMegabytes` = 1,024 MB, or the sectional peak plus 10 %), worked in sections. With completed ones their highest plus 10 %, with one section as the fallback.
- A stopped full run counts only when younger than 6 h (`ownLimit.forgetMilliseconds`) and newer than the last success. Sectional runs, stopped or not, teach the sectional class, which may now exceed 1,024 MB.
- Sections in every path: grown (the reservation is given back and a section is reserved; the queue place is lost), direct, inside another booking (holds a section: runs in sections; else grows to a section, deferred after 300 s), background (asks for the size, then a section, and now runs under the memory guard and the own limit, which it did not before), promote mode (one read generation per entry).
- Every memory deferral prints the sentence of `deferredPattern` with its seconds; a test takes the pattern from the schema file.

### Not part of the stage: a waiting renewal survives a restart of the helper
Keep the arrival time of the waiting request in the flight record of the helper and pass it as `queuedSinceMs` to the next admission; the gate already honours it. It touches worker-readiness' files.

### Not known, not run
- The peak of a renewal on a worker; whether 1,024 MB is enough there (the guard stops it if not, and the next one asks for more).
- No type check (main session), no run on a worker, no real renewal.
- A fresh machine stays in sections: only a completed full publication makes it ask for full mode, and a sectional run records none.

### For the next native build (not in the stage, both files are native inputs)
`🏛️sealed/🔣️.json` and `🏛️sealed/🧬️schema/🔣️.json` are `include_str!` targets of the native repo, so the stage leaves them unchanged.
- `promotion.verify.publicationMegabytes`: 1536 becomes 1024, then `publicationSizeV1` can drop its `Math.min` with `segmentMegabytes`, and the sizes in `size.test.ts`, `size.py` and `phased.json` follow.
- Schema descriptions: `publication` (a machine without a completed publication asks for one section and works one entry at a time; sections are the fallback in every path; a sectional run that was stopped is taught by the sectional class; a stopped full run is forgotten after `ownLimit.forgetMilliseconds` or a later success), `publicationMegabytes`, `checkMegabytes` (grows to the size of the publication), `segmentMegabytes` (the size of a section before one was measured, no longer a ceiling), `segmentFloorMegabytes`.

### Sync (read)
The sync service's code digest follows literal dynamic imports, so it covers eight files of the stage. Measured by the main session at 08:54: all twelve machines asked run the native daemon, and none restarted after a file of the digest changed at 01:31.

### After the landing (renewal live since 10:56:07)
- **Measured:** every neighbourhood file run. Reds, all also red with the old text: `size.test` (16 GB floor expected 3,276, is 2,457), `settle-release` (due.idle case), `host-start-refresh`, `refresh-idle`, `📏️closure`, three trampoline cases.
- **Measured, 11:09:** g1-m10 and g1-m15 had not renewed. Their `serving.json`: waited 300 s for 1,024 and 989 MB; spare memory was -1,471 and -752 MB. The ask is now small; the hosts had no spare at all.
- **Read:** `size.test` pins the old admission floor of 20 %; `admission-floor-stage` made it 15 %. The test is wrong.
- **Stage `explicit-renewal-is-exact-stage`** (not landed): promote mode refuses a file that does not parse (test and README say why), and the two readiness and bootstrap tests run without the per-host spread. All 33 trampoline cases pass on it, in five parts.

## What a waiting call holds (30 December, reading; nothing built)

**Measured** on the hub with `repo capacity run --memory=100000`, `footprint`:
| Process | child `/bin/sleep` | child is `repo` itself |
|---|---|---|
| native `repo` | 10 MB | 9 MB |
| bun, live `🚪️door/📜️script.ts` | 67 to 69 MB (peak 181) | none |
| bun, sealed door | 22 MB | none |
| bun, door-kernel | 130 to 159 MB | none |
| native worker and child | none | 10 + 1 MB |
| together | 231 to 258 MB | about 20 MB |
The profile of the first case says `capacity.native.declined … disk`.

**Read**
- Each parent stays only to wait for its child: the live script is the restart supervisor (`🚦️trampoline/🟦️.ts:354`) and holds the pin; the sealed door holds a pin lease and spawns the kernel (`🚪️entry/🚀️kernel/🟦️.ts:31-45`).
- The kernel is the general command runtime (`⌨️command/⚙️runtime`): 5,444 files, 54 MB of source (graph, remote execution, cargo, storage). The door is 122 files, 1.3 MB.
- The native wait exists. `🏃️run/supervisor.rs:121` declines it for a child that is not `repo` when `💽️disk/🦀️.rs:149-155` `supports_child` is false; `select` (`:100-108`) asks for a disk wait whenever a disk state exists and the policy holds, not only when the disk is short (36 GiB free, level ok here).
- The warden counts loader processes as `bun-eval` (`🛡️warden/🟦️.ts:773-779`); g1-m17: 87 processes, 7,708 MB.

**Inferred**
- Node and bun cannot replace themselves (no exec), so the JavaScript chain cannot shed itself; the native front can avoid building it.
- One place: make the native wait keep the child (`supports_child`, or `Scope::supports` in `💽️disk/physical.rs:166`). Not determined: why `supports` is false on this volume. Native `repo` change, so it needs the next native build.
- Not measured: how many of m17's 87 are `capacity run` calls and not other commands.
