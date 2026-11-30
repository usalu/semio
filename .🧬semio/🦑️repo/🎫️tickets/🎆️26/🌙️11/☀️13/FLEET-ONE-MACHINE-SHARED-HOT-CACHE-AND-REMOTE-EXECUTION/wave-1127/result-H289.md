ready to land (3 stages, independent; gate check pending (train)): /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H289/stage-buildvcs, /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H289/stage-nomake (edits native bootstrap 🐚️.sh: land with --rebase AFTER H265/stage-rustup-pin, whose base is stale vs live), /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H289/stage-ledger (capacity decision + plan-booking test)

# Result H289: per-worker readiness after B2 (17:35, 11/29)

## m06: NOT a B2 regression
ready.json: workspace stage failed, attempt 19, backoff. ready-log-workspace-failed.txt: `repo-mcp:build:prototype` -> "go: cannot load module ...h197-go-o6BzuG/... listed in go.work". Same leaked go.work line 37 (live go.work mtime 06:47, tracked) as m01/m02 (their failures date from 13:51, before B2). Cause: leaked scratch module in go.work, scratch dir removed by collection. Fix: H265/stage-gowork (in B3). refused.json is from 11/14, unrelated. No REGRESSION line needed.

## Per-worker table (17:35)
| worker | state | current cause (evidence) | fix | after B3 |
|---|---|---|---|---|
| m01 | workspace running 1h, attempt 6, adopted | go.work leak (repo-mcp build) | stage-gowork | pending |
| m02 | workspace running, attempt 8 | go.work leak; slow graph read | stage-gowork | pending |
| m04 | native failed, attempt 37 (Steam Deck, /home/deck/semio) | tools stage now passes (ready-log-tools 17:19). Native: (1) launcher build "error obtaining VCS status: exit status 128, use -buildvcs=false" (installer 🐚️.sh l.297 builds in mktemp dir without the flag); (2) pacman needs root, "missing: make" (only reported, setup continues) | stage-buildvcs (this lane); make: needs a person with sudo (or the tools partition providing make) | pending |
| m05 win | workspace running | graph read round 3, "a new pass starts: 1 path changed under the read, 7 owners forgotten": file churn restarts the read (H271/H277 graph chain), sidecar code stale (19 h) | none in this lane | open |
| m06 | backoff attempt 19 | go.work leak | stage-gowork | pending |
| m08 | workspace running 3000+ s in capacity wait | run-many needs 512 MB, spare 12-570 MB: 3.6 GB reserved not resident behind two 2600 MB queued commands, 16 GB host with human apps 10 GB foreign | H256 need-based admission (not ready) | open |
| m09 | no ready.json | never came online | user | open |

## Coordinator correction (17:4x): m08 ledger and m04 make
- stage-ledger: root cause found in code, not measured on m08 (its ledger rows are not readable without access to the machine; fleet status shows only totals: 6 grants, 15600 MB reserved, 888 MB resident). The only unbounded "reserved but not yet resident" charge in the decision is the graph plan's wanted-size gap (bookedOf: a graph-plan below its wanted size is charged min(wanted, share) however long it stays below it; plans of the workspace stage run for hours). Now the gap is booked only until the plan settles (memory.settledAfterMilliseconds, 15 min, since admission/resume), after which it is charged what it holds like every other settled grant; small compile units fit again. New test case in plan-booking (young plan waits, old plan admits, resumed plan waits again). Proof: plan-booking 4 pass 0 fail on g1-m10, retained 1/0 on g1-m15, ledger-update 3/0 on g1-m11 (proof overlay). Not done: naming the holder in the waiting line (needs message schema + fixtures, and the m08 ledger to see which grant holds the 3.6 GB), plateau evidence (peak-last-rose time) for ramping grants. Reclaim on holder death already exists (readGrants: pid alive + start/reuse check + boot + 6 h heartbeat staleness). Open item: measure on m08 after landing (reserved-not-resident in its waiting line should drop to the settled charge within 15 min).
- stage-nomake: no code in the repository runs make (CMake presets use Ninja, no crate in the live lockfiles needs it); the bootstrap only listed it as required tool and package (dnf, zypper) and logged it missing. Removed from the required-tools report, the package lists and the manual-install hint. m04 itself still fails on the launcher VCS error until stage-buildvcs lands.

## After B3 (watch 18:04-18:34, 11/29): no worker reached Ready
go.work healed 18:03 (stage-gowork landed). stage-buildvcs also live (launcher installer has the flag).
| worker | 18:34 | note |
|---|---|---|
| m01 | running workspace, attempt 6 | graph read 176 s, 60551 source observations; restarted at B3 |
| m02 | backoff attempt 9 | workspace "Build invocation failed (1)" (nx backend 🟦️.ts:60) after a 616 s run (norm-din4108-rs cargo 470 s); the real rustc/nx error line is not in ready-log-workspace-failed.txt: needs the failing task's output (next lane) |
| m04 | running tools, attempt 0 (new code) | native stage passed after stage-buildvcs ("Native (Unix) bootstrap complete" 18:19); now tools waits 871 s for command capacity (need 2048 MB, 2415 MB spare, behind an earlier request): capacity convoy, same class as m08; rustup pin (stage-rustup-pin) still to be seen |
| m05 | running workspace | graph read 1862 s, now "sealing and publishing the graph" 177 of 600: progressing |
| m06 | running workspace, attempt 19 | graph read 2002 s round 1; go.work error gone |
| m08 | running workspace | waiting for the repo graph service; capacity convoy not yet re-measured (stage-ledger not landed) |
Not landed yet: stage-ledger, stage-nomake. Retired with this handover.
