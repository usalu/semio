# AU1 Audit: Have Today's Landings Reached the Fleet Workers?

**Verdict: not reached.** Today's landings (first at 16:29, last at 18:36) are in the live shared tree (the landed files carry 16:29 mtimes). The fleet's own replica verdicts show 13 of 15 reporting workers as diverged, lagging or stale, and the workspace generation predates every landing. The 3 workers that report `ok` still differ from the reference by 37 to 39 files, so they cannot be counted as reached either. Per-file replica state is not exposed by any read-only command, so this is a verdict on the tree-level signals only.

Sampled at 19:50 local, 2026-12-03, with `repo fleet status` (read-only). The reference tree is `g1-server`.

## Per-worker state

| Worker | Platform | Liveness and stage | Tree vs g1-server (files differing) | Replica verdict | Event lag | Last readiness record | Generation older than 16:29 |
|---|---|---|---|---|---|---|---|
| g1-m01 | macos | working, workspace 5/5 | 40 (JSON `onlyThere` 40, `onlyHere` 0) | diverged | not reported | 2 s | yes |
| g1-m02 | macos | working, workspace 4 | 11 | diverged | not reported | 18 s | yes |
| g1-m03 | macos | working, workspace 13 | 38 | diverged | not reported | 13 s | yes |
| g1-m04 | linux | working, tools 4/5 | 37 | lagging | not reported | 1 s | yes |
| g1-m05 | windows | working, dependencies 3/5 | 4335 (15 one side, 4316 the other) | lagging | not reported | 9 s | yes |
| g1-m06 | macos | working, workspace 9 | 39 | ok | not reported | 1 s | yes |
| g1-m07 | macos | working, tools 4/5 | 37 | lagging | not reported | 1 s | yes |
| g1-m08 | macos | working, workspace 34 | 39 | ok | not reported | 3 s | yes |
| g1-m09 | - | enrolled, no sign of life, no readiness record | n/a | n/a | n/a | none | cannot tell |
| g1-m10 | macos | working, workspace 17 | 37 | lagging | not reported | 37 s | yes |
| g1-m11 | macos | silent, stale readiness beat | 2673 (2643 one side, 26 the other) | stale | 37241 events behind (bound 2000) | 30488 s (8.5 h) | yes |
| g1-m12 | macos | working, workspace 16 | 37 | diverged | not reported | 6 s | yes |
| g1-m13 | macos | working, tools 9 | 34 | diverged | not reported | 23 s | yes |
| g1-m14 | macos | working, tools 8 | 33 | lagging | not reported | 19 s | yes |
| g1-m15 | macos | working, workspace 28 | 38 | ok | not reported | 4 s | yes |
| g1-m16 | macos | working, tools 6 | 46 (13 one side, 33 the other) | lagging | not reported | 4 s | yes |
| g1-server | macos | reference, not a worker row | reference | reference | n/a | n/a | yes |

Notes on the columns:
- "Last sync time" is not exposed. The last readiness record age is the closest signal, and it is not a sync time.
- The replica event lag is reported only for g1-m11. Other workers show only the verdict.
- The JSON and text labels for the file-difference direction disagree (`onlyThere` in JSON, "only here at the worker" in text). The counts are shown as reported.
- `fleet status --section=sources` reports 5 of 16 sources failed (backlog, storage, workers, memory, rates). The worker rows still came back, but the picture may be incomplete.

## Step 2: per-file check

- Sampled files: `🌐️remote-cache/🖥️server/🟦️.ts` (U2, 16:29), and the first listed files of U1c (16:50) and H480c (18:30). The landing logs name the files, and the U2 file is present in the live tree with a 16:29 mtime.
- No read-only command exposes a per-file replica view for a worker. `repo fleet status --detail` and `--json --section=workers` give only tree counts and verdicts. `repo sync` and the replica tooling were not run, since the audit is read-only.
- So the per-file state of these three files on each worker is unknown. The tree-level counts above are the evidence available.

## Step 3: workspace generation

- Generation 0 was built cold 7.5 h before the sample, at about 12:20 local, and verified 100 % of 5529 owners 8.2 h before the sample, at about 11:40 local. Both predate the first landing at 16:29.
- The sealed implementation snapshots were promoted about 78 h ago and have drifted (479 and 528 changes since). They predate every landing too.
- Per-worker generation numbers are not reported. Only the cluster generation is, so the per-worker check is inferred from the tree state and the cluster generation.

## Landings checked (today, after 15:00)

Landed: U2 (16:29, 10 files), U1c (16:50, 11 files), B170558 (17:45, covering H468h and U5), H480c (18:30, 18 files), B183054 (18:36, covering P1b). Refused or red in the same window: U1, W1, U3, U6, C1, K1, H480b, P1, LR1tc, LR1tc2, U3b, H419r, R7, K1b.

Source files: `T/🗑️generated/H403/train.log`, `land-U2.txt`, `land-U1c.txt`, `land-H480c.txt`, `land-B170558.txt`, `land-B183054.txt`. Fleet snapshot: `/private/tmp/claude-501/s/902427496559/scratchpad/au1-workers.json`.
