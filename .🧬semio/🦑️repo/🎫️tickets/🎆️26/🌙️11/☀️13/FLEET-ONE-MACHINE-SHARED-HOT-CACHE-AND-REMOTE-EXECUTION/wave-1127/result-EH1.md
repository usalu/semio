ready to land: /Users/ueli/semio-wave-sp/1206/EH1/a (4 files, queued as EH1a, no `after`; 6 settle tests + 37 existing edit-health tests green in a symlink overlay; the fixed 120 s timer is replaced by a settle rule; precheck and stage-restricted tsc: see the end)

# EH1 (12/06): the edit-health gate settles on quiet, not on a timer

## Dedupe
- Landed: H382 (replica edit-health + bounded wait), H445A1 (typed wait), SC1s1 (scoped proof: a break the command cannot read does not wait). Queue: nothing else touches `🚒️edit-health` (AW1a touches `replica/🟦️.ts` only; FI1 touches format-stamps). No `after` needed.
- SC1s1 already removes the wait for breaks outside the command's proven read set. What stayed: every break the command may read, and every command without a proof (the Go test case of `go-test-file-edit-health-reach.md`), waited the full 120 s (`maximumWaitMilliseconds`, polled every 5 s) even when nobody had touched the failing file for minutes. That is the measured ~2 h/day.

## What the gate waited on (before)
The wait polled the fleet store records (`origins/*/edit-health.json`) every 5 s for at most 120 s, until the broken lane checked clean. A tree that is stably broken (peer left, or the break is slow to fix) never heals inside the window, so the wait always ended by timer ("starting anyway"). It did not ask for host capacity itself (the 174 s capacity wait of the evidence was the test-file snapshot admission that follows the gate); only the daemon's own check runs under a grant, and the gate never waits for it.

## Change (4 files)
1. `🧬️schema/🔣️.json`: policy `settleMilliseconds: 60000` (the FI1 settle window), messages `defer.settling`, `defer.settled` (en/de), definitions `Settlement`, `SettleFixture`.
2. `🟦️.ts`: `editHealthQuietInV1(records, now, written, limits)` = ms until the failing files of all live broken lanes were quiet for the window (last write per file, else the moment the lane broke; a future write counts as now; stale and ok lanes ignored). `awaitHealthyTreeV1` takes `written`; when the tree is quiet it says `defer.settled` (what is broken, quiet for 60 s) and returns `settled` at once; otherwise it names the files, who edits them and how long it will wait (`defer.settling`) and sleeps exactly to the quiet deadline (capped by the poll and the 120 s ceiling), re-reading the records and file times each poll, so a peer that keeps writing extends the wait and a repair ends it.
3. `⏳️wait/🟦️.ts`: `editHealthWrittenAtV1(root)` = max(mtime, ctime) of the failing file (the replica may keep the source mtime; same rule as FI1), `undefined` for gone files, absolute, drive-letter and `..` paths. `waitForHealthyTreeV1` passes it by default (`written` is injectable) and returns `settled` additionally. Callers (door, invocation, land flow) ignore everything except `cancelled`, so no call site changes. The wait still runs after the scope filter, so it only ever considers files the command reads.
4. Tests (new files, existing ones untouched): `🧪️tests/🪟️settle.ts` (6 tests), `🔣️settle.json` (14 schema-closed vectors), `🐍️settle.py` (independent oracle, plain Python from the policy numbers; equals the TS function on all 14 vectors).

## Before / after (`🧰️scripts/EH1/measure.ts`, output `measure-EH1.txt`, overlay, virtual clock; D real clock)
| situation | before (fixed timer) | after (settle) |
|---|---|---|
| quiet broken tree, failing file reachable | 120 s, gave up | 0 s, settled |
| peer last wrote the reachable file 20 s ago | 120 s | 40 s (until quiet), settled |
| peer editing an unrelated file, proof present | 0 s (SC1s1) | 0 s |
| peer editing an unrelated file, no proof (e.g. Go) | 120 s | 0 s if quiet, else at most 60 s after its last write |
| peer keeps writing for the whole ceiling | 120 s | 120 s (ceiling kept, "starting anyway") |
| peer repairs it | at next poll (<=5 s) | unchanged |
| real clock, quiet reachable break | | 0.00 s |

## Proof
- Overlay `~/semio-wave-sp/1206/EH1/ov` (shadow tree of symlinks to live with the 4 stage files; `bun --preserve-symlinks`, needed so consumers resolve the overlay module): `🪟️settle.ts` + `🧪️tests/🔗️signals.ts`: 11 pass; `🚒️edit-health/🧪️tests/🟦️.ts`: 37 pass (273 expects), same count as live.
- Snapshot door tests could not be judged in the overlay (the overlay breaks `captureRevisionV1`, unrelated to this change); the door ignores the wait result except `cancelled`, and its tests use an injected `read`.
- Capacity: test asserts the wait module imports no host-capacity or capacity reservation code.

## Open follow-ups (numbered)
1. Journal integration with AW1a: replace file-time quiet by "no open write window in the replica's generation" once AW1a lands; `written` is the seam.
2. The Go/other-lane proof (`go-test-file-edit-health-reach.md`): a schema-authored per-suite read declaration would make unrelated TS breaks free there too; the settle rule already bounds the cost to at most 60 s after an actual write.
3. The 60 s window duplicates FI1's `settledLoad` window number in a second schema; unify into one shared policy value after FI1 lands.
4. The record's `files` list is capped at 20; such a list may hide an edited file, so the lane's last check counts as a write for it (vector `truncated-list-counts-last-check`).

## Precheck and typecheck
- `conflicts.py`: `EH1a OK` (13 min under fleet load). Queued as EH1a, appended at the tail.
- Stage-restricted tsc over the 3 TS files in the overlay: no error in any edit-health file (28 min under load; run before the one-line truncated-list guard, which only adds a number comparison; its tests re-ran green: settle 6/6, edit-health 37/37).
