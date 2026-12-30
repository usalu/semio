# The ten causes that cost most today

**Replaced at 11:42 by `blockers-ten-1142-2026-12-30.md`.**

30 December, 09:50, local times. Reports are joined by cause: since 29 December 00:00 / today / after the triage of 06:12.

**How far the numbers carry**
- Reports contain no minutes. Where a time stands below, it was measured elsewhere, and the source is named.
- The counts are too low. No reports arrive from g1-m02, m06, m08, m11, m12, m17, m20 and m22: their files are not sent. m17 and m11 have the least room of all (0 % and 8 % of the minutes).
- The order weighs reports, machines and measured time. It is a judgement, not a sum.

| # | What happens | Reports | Machines | Cause | Owner | TypeScript alone? | Stage |
|---|---|---|---|---|---|---|---|
| 1 | Tests and type checks wait for memory or end without a result (g1-m11-889, m11-918, m14-675, m22-181) | 49 / 34 / 15 | m03 m10 m15 m16 m18 m21 | Memory is full of long-running helpers and of bookings from declared peaks. Room for a 300 MB job, 08:08 to 09:12: m10 4 % of the minutes, m03 22, m15 37, m18 and m21 50 (remote-cache-exec). 46 MCP servers hold 20.5 GB. | remote-cache-exec, lean-builds | yes, for the two cures named | `mcp-light-front-r2` (in work), `typecheck-7-typescript` (in the hub's test slot) |
| 2 | A small read waits minutes behind builds (g1-m07-861) | 14 / 9 / 7 | m03 m16 m18 m21 | `repo tools exec` asks for 2,048 MB for any tool, even for one printed line. With `--light`, python on the hub started without asking (tried 09:47). Nothing in the waiting line says so. | lean-builds | open: the waiting line may come from the native `repo` | none. Telling the sessions needs no code |
| 3 | Runs are ended with 143 under memory pressure (g1-m07-684, m17-318, m18-1073) | 15 / 12 / 2 | m03 m07 m10 m15 m16 | The guard does its duty. What is wrong: runs started past our queue are ended without a word, and small ones are ended for one large one. | lean-builds | yes, by reading | none that is complete; 1 lowers the pressure |
| 4 | Renderings wait in a lottery for two slots (g1-m03-602, m03-609, m03-614) | 15 / 15 / 1 | m03 | `proof.sh` of the Staffage ticket has no order: one request waited 80 minutes while later ones passed. | the Staffage session on m03 | a shell script, not our library | none |
| 5 | Fleet runs are refused: "no live replica cut" (g1-m18-645) | 3 / 2 / 2 | m15 m18 | The sync publishes once per round, and a cut counts for 30 s. Rounds at 09:43: m15 86 s, m18 81, m21 78, m03 59. | change-sets | **no**, the sync program is native | `next-binary-rounds` (not compiled). Until then landing their waiting files shortens rounds |
| 6 | A stage's type check can never start on the hub and holds the only slot (g1-server-3797) | 1 / 1 / 1 | hub | It asks for 7,225 MB; the hub can give at most 1,006. | lean-builds | yes | `typecheck-7-typescript` (8 files, in test) |
| 7 | Files arrive before the files they import (g1-m14-554) | 6 / 5 / 1 | m07 m10 m15 | A change is sent file by file. Since 05:26, 9.2 % of the changes arrived in halves (main session). | change-sets | naming and asking: yes. Sending whole: no | `half-arrival` (being rebuilt) |
| 8 | The last step of a large release never gets its memory (g1-m18-1304, server-1337) | 8 / 4 / 2 | m15 m16 m18 m21 | One crate needs 4 to 10 GB. One release kept 1,136 finished units and still did not start its last step. | lean-builds | no, the crates must be split | none for `energy_model_mutations` and the site components |
| 9 | Project queries fail, the graph is missing (g1-m18-1232) | 6 / 4 / 0 | m16 m21 | No sealed graph was published on the machine. Four reports came after `fleet-graph-is-served-first` landed on 29 December, 21:15; none since 05:35. | lean-builds | not checked | none open. First ask m16 and m21 whether it still fails |
| 10 | The memory guard ends although its successor did not start (g1-server-3752) | 1 / 1 / 0 | hub | The old guard lets go before the new one holds the lock. No guard from 05:44:32 to 05:47:52. The hub's log holds many more failed handovers, without times. | lean-builds | yes | design only: `design-guard-never-vanishes-2026-12-30.md` |

## Not among the ten

- **g1-server-3265, the quiet switch without an end:** 14.5 hours once, lifted at 05:02, no such file now. `hub-slot.py` still accepts one without an end, so it can happen again. A few lines of Python; owner: main session.
- **g1-m18-1306, store answers 507:** no report since 03:40, cured by compression and the freed disk.
- **g1-m03-619, new at 09:38:** a release stops because the timing file `cargo-phases.jsonl` in the Rust cache was just written. Seen in two runs. Worth a look by lean-builds, because it blocks the house viewer.

## Added at 11:28: the file event service of macOS

`fseventsd`, by the published records of our guard (memory with its compressed and swapped part):

| Machine | Size | File events of the sync |
|---|---|---|
| g1-m10 | **23.5 GB** (3.8 in RAM) | stopped answering several times today, last live again since 11:20, one miss |
| g1-m15 | 9.9 GB (4.7 in RAM) | live since 29 December, no miss |
| g1-m11 | 7.6 GB (2.3 in RAM) | live again since 11:21, one miss |

The other twelve that report are not named by the guard and have no miss. On m10 this is probably the largest part of the memory trouble of cause 1: more than the 16 GB of the machine. Swap there grew from 1.0 GB (28 December, 22:40) to 14.0 (30 December, 08:00).

**Does the sync's git wait for a hanging monitor? No, by a test.** In a throwaway repository with a counting monitor, the questions of the installed program (`git log` for all names, `git log` for one path, `rev-parse`) and `cat-file` asked it 0 times, `git status` once (`which-git-asks-the-monitor.py`). So the 10-second limit on the workers has another reason. People and tools there who run `git status` can hang all the same.

**What can hold up edits instead (not proven):** when the event service does not answer, the sync finds changes only by its scans, and says so in m10's log.

Our guard may not restart the service ("restart refused"). It takes the user's password. Such a restart is another step than a restart of the Mac; on g1-m11, one of the seven, the Mac must not be restarted.

**What the sync does when only `fseventsd` restarts** (source of the installed program, commit d9a463a0f42; log of m10):
- It opens the events again by itself. Each minute it touches a test file; after two misses it calls the source dead, opens a new stream, and says so. Until then it finds changes by its scans.
- Its program is not restarted. On m10 it reopened at least ten times between 10:05 and 11:22 today, and the program runs since 27 December.
- What changed in the gap is not reported afterwards; the scans find it. A file changed in the gap whose text equals an older text of the fleet is held as stale instead of being sent.
- Not known: whether opening the stream can block while the service is starting. If the loop stood still for 20 minutes, the program would be restarted. Nobody has restarted this service on a worker yet.

## Where an afternoon gains most

1. Tell all sessions: `repo tools exec --light` for short reads (cause 2). No landing needed. Try it first on a machine under pressure; on the hub it was tried without pressure. `rg` is no registered tool, and `rustfmt --light` still queues, for at most 300 s.
2. `typecheck-7-typescript` (causes 6 and part of 1).
3. `mcp-light-front-r2` (cause 1, and with it 3).

51 blockers are open again since 06:12, most of them causes 1 and 2. They are counted here, but not yet joined in the journal.

Script: `blockers-cost-2026-12-30.py`.
