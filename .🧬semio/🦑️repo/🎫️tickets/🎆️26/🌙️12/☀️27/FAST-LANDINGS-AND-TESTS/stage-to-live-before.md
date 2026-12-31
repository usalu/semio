## (a) Landed TypeScript stages, 30 18:00 to 31 04:34

Finished: newest time of `tree/` and `stage.json` (measured; 'not known' if changed after the landing). Landed: creation time of the rollback folder (measured). Last paper: T = OFFICIAL line, Y = type check, P = would-promote; only logs still on disk.

| Stage | Finished | Last paper | Landed | Finished to live, min | Papers to live, min | Source of last paper |
|---|---|---|---|---|---|---|
| `producer-knows-the-fence` | 30 16:48 | 30 18:24 | 30 18:25 | 97 | 1 | inferred: log end of P |
| `draw-scope-geometry` | 30 18:40 | 30 18:48 | 30 18:49 | 9 | 1 | inferred: log end of P |
| `setup-folder-is-protected` | 30 18:38 | not known | 30 19:06 | 28 | not known | not known |
| `a-held-class-holds-fleet-runs-too` | 30 18:17 | 30 19:17 | 30 19:22 | 65 | 5 | inferred: log end of P |
| `a-private-run-takes-no-fingerprint` | 30 20:33 | not known | 30 20:59 | 27 | not known | not known |
| `installed-repo-check-keeps-times` | 30 21:11 | not known | 30 21:12 | 1 | not known | not known |
| `cache-server-holds-its-folder` | 30 19:08 | not known | 30 21:33 | 145 | not known | not known |
| `restart-keeps-its-proof` | 30 20:37 | 30 21:41 | 30 21:44 | 66 | 3 | read: report 21:41 'complete' |
| `a-far-head-is-not-passed-for-ever` | 30 20:13 | not known | 30 21:56 | 103 | not known | not known |
| `interrupted-verification-is-recovered` | 30 21:54 | not known | 30 22:12 | 18 | not known | not known |
| `a-tree-is-verified-in-its-own-module` | 30 22:29 | 30 23:01 | 30 23:12 | 43 | 11 | inferred: log end of Y |
| `store-writer-test-drives-its-time` | 30 22:06 | 30 23:01 | 31 00:05 | 119 | 64 | inferred: log end of Y |
| `old-tools-say-why` | 30 22:16 | 30 23:01 | 31 00:05 | 110 | 64 | inferred: log end of Y |
| `mcp-light-front-r2` | 30 23:59 | 30 23:01 | 31 00:05 | 7 | 64 | inferred: log end of Y; stage changed after that paper |
| `partitions-say-their-receipt` | 30 20:55 | 30 23:22 | 31 00:06 | 192 | 45 | inferred: log end of PY |
| `no-large-folder-is-cloned-at-once` | 30 21:45 | 31 00:17 | 31 00:21 | 155 | 3 | inferred: log end of PTY |
| `hub-executes-nothing-for-others` | 30 23:02 | 30 23:33 | 31 00:26 | 84 | 53 | inferred: log end of Y |
| `the-preparer-ends-clean` | 31 00:35 | not known | 31 00:47 | 12 | not known | not known |
| `a-repair-does-not-wait-for-every-file` | 31 01:25 | 31 02:11 | 31 02:12 | 47 | 1 | inferred: log end of PTY |
| `roles-say-their-memory` | 31 01:20 | 31 02:14 | 31 02:16 | 56 | 2 | inferred: log end of PY |
| `a-call-that-cannot-be-served-is-told-so` | 31 00:08 | 31 02:20 | 31 02:21 | 133 | 1 | inferred: log end of PY |
| `a-new-lane-clears-what-it-needs` | 31 01:57 | 31 02:27 | 31 02:32 | 36 | 5 | inferred: log end of PY |
| `new-files-of-six-stages` | 31 02:38 | 31 02:45 | 31 02:47 | 10 | 3 | inferred: log end of TY |
| `second-step-a-refusal-and-roles` | 31 02:55 | 31 03:36 | 31 03:39 | 45 | 4 | inferred: log end of PTY |
| `a-renewal-looks-again` | 31 00:40 | 31 03:36 | 31 03:39 | 180 | 4 | inferred: log end of PY |

Left out as not TypeScript (Rust, data or locks only): acoustic-component-is-cdylib-only, block-include-path, draw-canvas-output, draw-m10-whole, energy-editor-builds, givers-of-four-stages, gltf-names, hub-lock-only, norm-exactness, puzzle-gesture-scope, the-site-packer-is-declared.

## (b) Median and spread

- Finished to live: 25 of 25 stages; median 56 min, quartiles 27 and 110, smallest 1, largest 192.
- Last paper to live: 18 of 25 stages; median 4 min, quartiles 2 and 36, smallest 1, largest 64.

## (c) Where the time goes, runs that ended since 30 20:30

Summed over runs that work beside each other, so it is run time and not clock time. Waits for a turn, a slot and the copy lock are counted from their once-a-minute lines (inferred, about half a minute per wait); copy, link check, tests and would-promote are printed by the runs (measured); type check is from the run's own start stamp to the end of its log (inferred, holds overlay and memory queue); the would-promote lock wait is log life minus its own time (inferred). Overwritten logs are lost.

| Step | Runs | Median, s | Total, min |
|---|---|---|---|
| waiting for a light turn | 65 | 390 | 2311 |
| waiting for a hub slot (all kinds) | 36 | 1403 | 1444 |
| copy lock wait | 85 | 30 | 413 |
| type check | 39 | 573 | 368 |
| would-promote itself | 18 | 375 | 128 |
| would-promote wait at its lock | 18 | 379 | 128 |
| tests | 43 | 125 | 112 |
| copy (light run) | 46 | 32 | 54 |
| link check | 44 | 56 | 53 |
| of it: light waits of runs that never started | 17 | 1110 | 1172 |
| of it: queued type checks | 28 | 1403 | 964 |
| of it: hub slot waits of runs that never started | 10 | 2532 | 503 |
| of it: its copy, lock wait included | 18 | 185 | 84 |

Of the runs that did start: waiting for a light turn 1140 min, waiting for a hub slot (all kinds) 940 min.

## (d) Largest step: waiting for a light turn

2311 min over 65 runs, median 6.5 min, longest 324 min; 27 runs waited or worked more than 10 min. Next: waiting for a hub slot (all kinds) 1444 min, copy lock wait 413 min, type check 368 min, would-promote itself 128 min, would-promote wait at its lock 128 min, tests 112 min, copy (light run) 54 min, link check 53 min.

Evidence and limits, read from the logs: the largest single waits are still waiting at their last line (for example `twins.log.1`, 30 22:50 to 31 04:15, 324 lines; `chain-a-portions.log.1`, 239 lines). Without the runs that never started, the light turn is still the largest step (1140 min against 940 min for a hub slot), so the answer does not depend on them (inferred). The median finished-to-live time is far above the median last-paper-to-live time, so most of it lies before the last paper; how much of that gap is queueing rather than editing is not known per stage, because overwritten logs are lost.

Repeat for "after": `python3 -I stage-to-live.py --since "YYYY-MM-DD HH:MM" --runs-since "YYYY-MM-DD HH:MM"` (redirect to a new file).
