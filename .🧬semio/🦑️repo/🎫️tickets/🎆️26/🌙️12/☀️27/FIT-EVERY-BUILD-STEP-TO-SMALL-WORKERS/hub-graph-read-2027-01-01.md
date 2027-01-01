# The hub's whole graph read of 1 January 2027, 01:23

**Read from logs, service files and code at 03:18 to 03:30. Nothing was ended or changed.**

- **Starter:** the owner pool, not the graph server. Log `build-agent.log`, 00:23:10 UTC: "owner pool: no wave of this record revision is published, the server starts a read to publish one". `🛰️sidecar/🏊️pool/🟦️.ts` starts it without asking the switch `refreshesItself` (false since 31 December). The record stamp (`semio.graph-record/2`) is a fixed text. A work list counts as current for 3 hours after its last publication (`manifestMaximumAgeMilliseconds`).
- **Pace:** 677 of 6,099 at 03:24, two hours after the start. Taken in between 02:45 and 03:24: about 75, in spurts. One helper: the background grant of 3,898 MB pays for the parent and one child (`backgroundGrantWorkersV1`); the service's width file (3 to 4) cannot widen it. The helper used 30 minutes of processor time in 112 minutes, so it mostly waited.
- **End:** a read is stopped after 12 hours. At this pace it needs 18 to 45.
- **Who waits:** nobody, "0 requests held" at 02:22:30 UTC.
- **What is lost if it ends:** the preparation, about 15 minutes. The stored records stay (`yieldedAsked`: "it continues afterwards from the owner records stored so far").
- **Whole graph on the hub:** none. The store was made on 24 December 03:58 and its `generations` folder holds no finished one. So no clearing of last night took it.
- **Queries on the hub:** `repo show project semio-hub-stdio-media` is refused in 0.5 s: "partition image `rust` is missing on this machine". The hub's Rust store `.cache/b/r` is a plain folder, without an image (known case of `an-active-store-is-taken-for-a-leftover-2026-12-31.md`). By that page g1-m02, m08, m10, m11, m14 and m17 have a plain store too; not tried there. This is independent of the read.

## Repair
Stage `the-owner-pool-asks-the-refresh-switch-stage`, sum 6987cafb…, 3 files: the pool starts a whole read only while the switch allows it. Four new cases. Tests queued at 03:25, types not run. Roll back: lay the old texts of the three files.

## Consequence to decide
With the repair nobody fills the fleet's project records ahead any more. They are then made when somebody asks for a project. To keep filling them, the work list would have to be published WITHOUT a whole read behind it; that is a stage of its own.

## It ended at 03:24:52
By an interrupt, in the service's own way, not sent by me. The service wrote: "the refresh gave way after 7301 s with 677 owners done". The store of project records held 11,695 files at 03:25:37, so the records are there. Until the stage is live the owner pool starts a new whole read as soon as it knows no current work list, by the code about three hours after the last publication (03:17), so from about 06:15.

## Is the repair in the key of the Rust records? No (03:36)
`shared-closures-of-a-stage.ts` resolves the 49 shared closures of the project records on live's text. None of the three paths of the repair is in one. Cross-check: the macro stage (live since 00:13:58) has 4 paths in 33 of them. A Rust record refers to these closures by name only (`toolReferenceV1`), and of 164 rows the read of 01:23 named as not holding, 1 lay in the shared tooling. So no landing of the night is shown to have made the records stale; the log names mostly single `Cargo.toml` fields.

## Commands on the hub
`show project` and `show projects --graph-policy=current` are refused (missing image `rust`; known on g1-m10 since 20 December, on the hub since 27 December at the latest). `run` and `affected` are not refused but slow. Since 31 December 12:00 nobody but me called any of them here.

The plan for one whole graph: `plan-for-one-whole-graph-2027-01-01.md`.

## The read of 05:45 to 06:00:59: nine helpers, and what holds it up
**It had nine helpers, not one.** The line "inferring projects with N worker processes" tells only the helpers just added: first 2, then seven times 1, all within ten seconds of 05:54. The gate admits them one by one. (The text misleads; to be changed by day.)

**It stood still because of one program.** Before the first project, the lists that many projects share ("shared closures in a child") are computed in ONE child, and all nine waited for it: from 05:54 to the end at 06:00:59, not finished. The same lists took 145 s at 05:29 in my own call. The load was about 45 on 10 cores and the read had niceness 19, which was condition a) of 04:55; I set it in the command, it was no accident of a shell.

**How long it takes with the right number:** more helpers are not the cure.
| Part | Figure | From |
|---|---|---|
| preparation | 9 min | this read |
| shared lists | 2.5 min in the best case, more than 6.5 min at niceness 19 under load 45 | 05:29 and this read |
| main process, one thread, per project | 1 to 1.5 s of processor time | read of 01:23 |
| for 6,099 projects | 1.7 to 2.5 h | computed |
| helpers: 1,474 open and about 1,110 to redo, 2.7 s of processor time each | 1.9 h together, 13 min among nine | 30 min for 677 projects in the read of 01:23; the 24 % to redo from my sample of 200 |

So about **2 to 3 hours**, if the main process gets a whole core; three helpers are enough for that. At niceness 19 beside other work it is a multiple, and I cannot name it. Assumed: a project taken over costs the main process as much as one just computed. Not measured; if it is cheaper, the read is shorter.

**What would really shorten it:** the 1 to 1.5 s of the main process per project. What it does in that time is not known yet.

## The short lists beside the people's work (pools' own records, 06:05:15)
They give way: of 16 machines only g1-m14 and the hub had children (3 each), all others 0 with the reasons "yielding", "nothing-fits" or "pressure". Together 1.4 projects a minute. Done: 800 of the first list, 105 of the 645 of 05:40.
