# What a landing costs the workers, and how it can cost less

28 December 2026. "Measured" comes from records or samples, "inferred" is marked.

## Measured

- The tools are 9 sealed kernels and one door. Each kernel holds 4,822 to 5,401 files, 4,815 of them are the same in all nine; together 5,495 files. One changed file among the shared ones renews all nine.
- Only files the tools import count. Tests and texts are practically never among them: 13 of 1,449 publications on this Mac in two days moved test files only.
- This Mac published its runtime kernel 65 times in 24 hours, typically every 6 to 48 minutes.
- Workers, 17 machines, 21:26 to 22:19: 14 finished builds on 9 of them, median 8.5 minutes, 2.2 to 15.3 (the table below shows the first 9 builds). g1-m08 (63 min), g1-m17 (47 min) and g1-m21 (over 12 h) were outdated all the time, with a failed build. Cause according to worker-readiness (22:20): unpublished edits of their own that no longer fit the landed files (m17, m21 `🪪️flow-grant`; m08 `⚖️placement`), not a broken landing. g1-m01, m07, m12, m15 and m20 showed no build; why was not checked. They keep serving with the previous tools meanwhile.
- Every serving worker waits on purpose before it builds: 90 seconds until the files are quiet, plus a fixed time by its name of up to 3 minutes (`🍽️serves/🧬️schema`, `promotionQuietMilliseconds`, `promotionSpreadMilliseconds`).

| Worker | From outdated to renewed, min | Intended wait of it, min | Rest: queue for memory and build, min |
|---|---|---|---|
| g1-m02 | 15.3 | 4.3 | 11.0 |
| g1-m03 | 12.0 | 3.8 | 8.2 |
| g1-m06 | 8.5 | 3.6 | 4.9 |
| g1-m10 | 10.5 | 4.4 | 6.1 |
| g1-m11 | 2.2, 4.2, 5.0 | 3.0 | -0.8, 1.2, 2.0 |
| g1-m14 | 11.8 | 4.4 | 7.4 |
| g1-m22 | 4.8 | 3.7 | 1.1 |

The rest has a median of 4.9 minutes, so the intended wait is the smaller part. Inferred: the wait was calculated from the code and the names, and counted as if the files had stopped changing at once; where they kept changing it was longer. One build of g1-m11 took less than its calculated wait (-0.8), so the split is good to about a minute, not better.

Correction, 22:14: an earlier version named 2 minutes plus up to 10. That is the rule for ordinary commands (`🏛️sealed/🔣️.json`), not the one the serving workers renew their tools by.

## Which stages renew the tools

`python3 -I landing-renews-tools.py <stage>...` answers it before a landing, in about a second (exit 0 none does, 1 at least one does, 2 nothing checked).

| Stage | Files | In the tools |
|---|---|---|
| machine-guard-2 | 15 | 0 |
| kernel-guard | 8 | 0 |
| service-home | 7 | 1 |
| bounce-names-the-machine | 4 | 3 |
| stage-test-on-workers | 15 | 8 |
| check-group-2c-a | 173 | 49 |

Limit: it reads the tools of this Mac as published last. A stage that renews nothing today can do so once a later stage imports its files (example from change-sets: `set-audit-stage` after the courier has landed), so the check is run again right before the landing. A new file counts only through the file that imports it, which is then a changed file itself.

## Proposal

1. **At once, no code.** Stages with 0 files in the tools land at any time; the windows are only for the others. This is about the tools only: whether such a landing also makes graph or test records outdated was not looked at.
2. **Small stage.** `apply-stage.py` prints this answer before a landing, so nobody has to remember the rule.
3. **Workers take finished tools from the first machine that built them.** Feasible, but not today:
   - The content is the same on every machine, but the manifest that gives the tools their name contains the path of the checkout (`root`). Machines with another path therefore get another name for the same content. `root` has to leave the manifest and be added when the tools start.
   - The files already lie in a store by their SHA-256; a worker would fetch the missing files and the manifest, check every hash, compare the manifest with its own live files, and still start the tools once on trial, as today.
   - What it saves: the time by name (up to 3 minutes) and most of the queue and build, for everyone but the first machine. What remains is the 90 seconds of quiet, the fetch and the trial start (3 to 9 s on this Mac).
   - The rule "nobody publishes, approves or seals a native binary" is not touched: these are source texts. Whether one machine may accept tools another one built is a question of trust; the main session put it on the user's list, and nobody builds it before.
4. **Smaller tools.** 4,815 shared files mean that almost every change hits all nine kernels. Which imports cause that was not examined.

Recommended order: 1 (in force since 22:12) and 2 now; 3 only after the user's decision.

## A shorter intended wait

| Value | Today | Proposal | Why |
|---|---|---|---|
| quiet | 90 s | 90 s | it keeps workers from building in the middle of a window that lands several stages one after the other |
| by name | up to 180 s | up to 60 s | saves at most 2 minutes, about 1 on average |

What the machines take, measured: up to 8 of 17 workers were behind at the same time, with 48 % CPU on average on those (3 samples only; "behind" includes waiting, so fewer were really building). 16 at once was never observed. What the hub and the remote cache take was not measured. So: change it, sample the next window with `tools-renewal.py`, and go back if builds fail or get longer. The value is itself part of the tools, so changing it costs one renewal.

The gain is small. The larger part is the rest column, and what fills it (queue for memory or the build itself) is not known yet.

## The 22:20 window, and what disturbed it

Ten stages went live between 22:20:17 and 22:21:32. The first workers had new tools between 22:25:47 and 22:28:07. At 22:31:41 a single file on live (`📸️snapshot/🪪️flow-grant`) was replaced, by no stage, with a version that lacks a function its importer needs. At 22:36 seven workers reported a failed build because of it, 11 of 17 were outdated. `flow-grant-again-stage` repaired it at 22:36:33.

Source according to the main session: g1-m21, 22:30:44, published without a base. The renewals before 22:31 are the figures of the window; the wave after it is counted separately.

So this window is not a clean measurement of "one renewal for ten stages". It shows something else: one wrong file outside a window costs the whole fleet a renewal.

Figures of the window alone (22:20 to 22:31, 22 samples): 8 finished builds on 7 workers, median 5.0 minutes, 0.5 to 7.0. In the hour before the median was 8.5. The two cannot be compared directly: builds that took longer than the 11 minutes until the disturbance are missing here, which makes the median look better than it is. Eight workers show two builds in this range, so ten stages did not cost every worker only one; part of it can be a build that had already begun before the window.

## Why the workers keep renewing although nothing lands (measured, 22:22 to 23:25)

`python3 -I tools-changed.py <HH:MM> [<HH:MM>]` lists who changed files of the tools. Seven changed files in that hour, in five waves more than 90 seconds apart:

| Time | Files | From | What |
|---|---|---|---|
| 22:30:44 | 1 | g1-m21 | broken `🪪️flow-grant` |
| 22:36:55 | 1 | hub | its repair |
| 22:53:45 to 22:54:27 | 3 | hub 2, g1-m18 1 | landing `provisioning-folder-stays`, and one edit of a worker |
| 23:03:17 | 1 | g1-m18 | `🛰️backbone/🔀️message` |
| 23:15:31 | 1 | g1-m10 | `📦️packages/🟦️typescript/🛰️backbone` |

After the last landing (22:54 to 23:25) the workers finished 29 renewals, median 4.5 minutes, up to 4 per worker. Two single files that people edited on workers caused two of the three waves in that time. So the landing windows alone cannot bring this down: edits of tool files on the workers have to leave together too (change-sets works on it, every 30 minutes), or the tools have to import less. Why the build tools contain the backbone messages at all was not examined.

