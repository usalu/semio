# Superseded builds, and the 21 areas the ledger lost

## What was found first: the ledger on live lacks 21 areas

The ledger (`caching/storage/ledger/🔣️policy.json`) says for each cache folder how large it may grow and when it is cleaned. g1-m03 had 101 areas, live has 84; 21 of g1-m03's are not on live, 4 of live's are newer.

- 19 of the 21 have at least one writer named in them that still exists on live (`ledger-areas-lost.tsv`). Whether each still writes there was not checked one by one.
- Without an entry only the rule for undeclared things holds: nothing is removed for 7 days, and no size of its own applies. **That it filled a disk is not shown**; nobody has measured these folders yet.
- The largest is `component-builds`: g1-m03's text notes 5.4 GiB for one build and gives the area 6 GiB. Only fresh builds go there, see below; the hub has no such folder at 15:10.
- The policy file is built into the native program, so nothing of this lands before a native release.

## The rule for superseded builds (main session, 30 December)

A fresh component build is superseded when all of these hold:
1. a newer SUCCESSFUL one of the same component set and target exists;
2. it is not one of the newest two of its set;
3. nobody has read it for 6 hours, 1 hour when the disk is below its trigger;
4. no lease and no running process holds it. This one is never relaxed.

| | g1-m03's version | This one |
|---|---|---|
| Kept per set | the newest successful one | the newest two |
| Waiting time | none, once its run record says settled | 6 h, or 1 h below the trigger |
| Newest unused for 30 days | may go by age | the same |
| Figures | partly in code | all in the policy: `keepNewest`, `unreadMs`, `unreadPressureMs` |

## Parts
1. `component-pass`: a marker `set.json` in each fresh build: set, start, manifests, success (g1-m03's text, 4 functions).
2. `ledger`: area `component-builds`, the marker's reader, the plan. Pure, with g1-m03's Python model extended by the two figures.
3. `cache-gc/runner`: reads the markers; asks again right before each removal.
4. The two tests that cannot load today come back with it.

**Corrected at 15:11: such a build is never reused.** `fresh` is chosen only by `SEMIO_NATIVE_BUILD_GENERATION`, which the release command and the driver stages name; everything else builds `warm`, in one shared lane. Each fresh build gets a new folder with a random name, and no later build opens it. So there is no reuse that could write a time, and "unread for 6 hours" is in practice "finished 6 hours ago". The rule stays right, the time stamp in the marker is not needed. It also means that this area grows with releases, not with daily builds.

## Order
After the stages that protect data. Everything in one stage with the native release. Part 1 alone would write a marker that nobody reads: a function without its caller.
