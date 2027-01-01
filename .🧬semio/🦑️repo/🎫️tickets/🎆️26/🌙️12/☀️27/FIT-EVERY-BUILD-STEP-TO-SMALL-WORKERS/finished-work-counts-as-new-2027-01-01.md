# What makes finished work count as new, and what it costs
Joint list of lean-builds and remote-exec for the coordinating session, due 1 January 2027, 10:00. Laid 06:30. Minutes are of Macs, not of a clock on the wall. **Do not add the rows: causes overlap, and the hours differ.**

| # | Cause | Minutes | Over what | How known | Cure | Who |
|---|---|---|---|---|---|---|
| 1 | Workspaces lock different versions of the same third-party crates (hub against root: 144 of 562, among them serde). 3,662 units had been compiled before in another workspace | about 75 | 44 carried checks of the night, 232 minutes, 7,623 units | computed by remote-exec (`drift-minutes.py`) | four crates on equal versions in root and hub (`serde` three, `allocator-api2`) make 462 of their 847 common crates equal; 60 are equal now. Stage `root-and-hub-share-their-serde-stage` (d455ffea…) is laid and accepted by the resolver, not compiled; it lands on an evening without anybody at work, after the nest line and palette, and is laid anew then. Hub and `✏️s`: 2,945 in common, 267 equal; 25 crates on the newer version make it 897, more versions do not help: the other 2,048 differ in major versions or in crates only one side has | remote-exec |
| 2 | Same folder and lock, but other packages asked for: Cargo joins the features of one call, so `serde_core` and everything above it differ. 1,630 units. Overlaps with 1 | about 33 | the same 44 checks | computed by remote-exec; example: 615 of 701 units in `whole-53-hub-2` | one fixed feature set per workspace with `resolver.feature-unification = "workspace"` (nightly only). Tried on three tiny crates: works. Real packages: not run, needs one run on an idle Mac | remote-exec |
| 3 | The describing tool: finished, but fetched as some 430 crates | 39 | 10 builds of the night | counted by play-on-the-fleet | the finished program in the store: stage `a-finished-tool-comes-from-the-store-stage` (f01e1d3f…) is laid; its TypeScript tests have not run, they wait in the light line. Whether it is really stored shows only the first real job | remote-exec |
| 4 | The macro crate carried the path of its folder | about 74 | until 00:14 | counted by play-on-the-fleet | live since 00:14 | done |
| 5 | Graph: after a landing of tools a stored record counts as stale on a machine although the files it names are the same (sample on the hub, 04:48: 185 of 194 stale, in 147 all named files still hold) | not known, see below | records of the night | sample by lean-builds (`which-results-hold.ts`) | judge a record by what it read, not by the list of all tools | lean-builds |
| 6 | Graph: manifests only on one Mac make it recompute good records and replace them | not known | g1-m06, m17, m22 | read by lean-builds | these Macs rest since 06:02; the lasting cure belongs to 5 | lean-builds |
| 7 | 5 to 8 compiled units per job that no line names | less than 2 per job | repeats of stdio-media | counted by lean-builds | the cache names every unit it compiles | lean-builds |

**Not finished work, but next to it:** the last two crates of every component are new by nature: 68 minutes in 20 green builds (play-on-the-fleet). Smaller last crates help, not the cache. Lean-builds, measured after 1 is live.

**What row 1 does not say:** how many of the 75 minutes the stage saves. Equal versions are needed for a hit, but the features of the call (row 2) must be equal too.

## Order we propose
1. Equal versions for root and hub (1), then equal features (2). Aligning the versions alone is not enough, as remote-exec has shown.
2. The finished describing tool (3).
3. The graph records (5).

## Graph: what the lists of the pools do NOT say (corrected 07:45)
- A line in `pool-published-*.txt` is written for a project a pool computed AND for one whose stored record it accepted. So repeated lines are no repeated work. Example: g1-m14 wrote 5,196 lines for 1,609 names; its own counter says 3,903 accepted, 38 computed (07:38). Earlier statements of ours that took repeated lines for repeated work, mine included, are withdrawn.
- The good side: on g1-m14 the records of two whole lists of about 1,600 projects are accepted. The sample of the hub is therefore not valid for every Mac.
- One computed project costs about 1.2 minutes of processor time on the hub (4 children, 39 minutes, 32 projects, 06:33). For a figure in minutes the number of needlessly computed ones is missing; the pools do not write it down. To be counted from now on, by the pools' own counters (`claimed`, `published`, `stored`).
- Seen on the way: on g1-m14 children end after one or two projects to give memory back (25 of 29 in 27 minutes, one after 93 s). Each new child opens the whole list again. Not measured what that costs.

## People's own builds since the morning
No figure. The evaluation of 07:30 knows only play's carried jobs, and the last of those began at 03:18. In them nothing was compiled twice after the macro repair, except 11 crates in one job (mathematical, 01:42).
