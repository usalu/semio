# 🧪️ Red TypeScript suites of the first turn

2026-12-23, 10:15. **Final run on the state of the cut: 110 files, 1818 cases green, 18 red, `race` without a result (time limit).** Every red file ran once more on today's live and on the chain, one after the other:

| File | Live, red | Chain, red | Only on the chain |
| --- | --- | --- | --- |
| `⚓️durable/🔌️power-loss` | 2 | 2 | – |
| `⚖️clash` | 7 | 5 | – |
| `📣️stale-report` | 1 | 1 | – |
| `🚒️edit-health` | 1 | 1 | – |
| `🥾️entry/🔬️real-module` | 2 | 2 | – |
| `🔒️boot-schema-reads` | 1 | 1 | – |
| `🛑️apply-guard` | 2 | 2 | – |
| `🛡️resilience` | 4 | 3 | – |
| `🏁️race` (ends at the time limit) | 5 | 5 | – (the same names) |
| `🩺️attest`, retirement undone | 4 of 14 runs | 13 of 14 runs | red on both, **more often on the chain**. Cause known: the replica remembers "no record" for 2 s (condition 45). Why more often: not checked |
| `🐕️apply-stall`, hanging read of the sync switch | 0 of 3 whole runs | now and then | **yes, caused by the chain.** See below |

**`apply-stall`:** the chain reads the switch also while following, before it writes. When the volume hangs just there, the daemon stops waiting, restarts and writes nothing, as it should (proven by the lines of the test before the red one), but the report names `turn:follow` instead of `loop:switch`. So the report is less exact; nothing unsafe. Repair after the first turn: the read of the switch gets a name of its own wherever it is asked.

The sections below are the causes as of 07:05.

How it was judged: 249 files ran on the merged state of 05:03, every red one also on a plain copy of live. Compared by the name of the case, not by the count. **proven** = seen in an output of both states or in a source line. **likely** = by reading. **open** = not known. "On live" always means: without this chain.

## Caused by the chain, corrected

One was a fault in the product, all others were tests that expected the old behaviour.

| Suite | What it was | Correction |
| --- | --- | --- |
| `🐕️apply-stall` (1) | **A real fault.** The new switch checks during writing had no time limit. If the read of `sync.json` hangs (a wedged volume), the daemon noticed the stall but never restarted, because its last publish waited for the same read | `mayWriteV1`: all askers share one read, no answer within 5 s means nothing is written. New case in `🔇️sync-switch.ts`. The Rust twin has the same fault, as live has; its repair is written, not compiled (`drafts/switch-bounded-rust.patch`), a condition for the first switch-on |
| `🪞️echo-revert` (2), `🧩️change-set/🧱️incident` (1) | The rule of patch 10: while the committed history cannot be read, a machine publishes nothing and names all waiting files. Live holds back only new files. The tests had a made-up, unreadable `.git` | A real repository in the test; both waiting files are expected in the record |
| `📍️relocate` (7) | The second machine got its `.git` through the sync | The test now demands the opposite: a move leaves the target's own `.git` untouched |
| `🚦️canary` (2) | The pack gate and its pause are gone | Both cases removed, they have no subject any more. The waiting time per file with missing content is unchanged |
| `🏷️apply-class` (1), `🔏️file-mode` (1), `🏁️race` (1 case) | Paths below `.git/`, or a removed file | Ordinary paths, entry removed, case about a Git input removed |
| `🩺️attest`, repair schedule (1) | The new restart cases stood in the shared table but not in its schema | Schema completed |
| `🥾️entry` ("4 processes left running", 1) | Seen once, green in the repeat. Comes from a case this chain adds | **Open**, can come back |

## Red on live by itself

| Suite (red cases) | How sure | Cause |
| --- | --- | --- |
| `🩺️attest`, retirement (1) | failure proven, cause open | After `retire a2 --undo` a file written while retired is published instead of kept back. **Condition for the first switch-on** |
| `⚖️clash` (5, on live 7) | proven | Case-only rename: `ENOENT lstat B.txt` on a disk that ignores case, **a real defect is likely**. The others: a flat folder below `lost/` where the test expects the old path (the copy is kept), and a different machine that keeps the old content (likely) |
| `⚓️durable/🔌️power-loss` (2), `💥️killpoints` (1) | proven | The simulated crash sees only asynchronous writes; a change set is written synchronously. **So no test here covers a crash while a set is applied.** Belongs to the file-loss work, a condition for the first switch-on |
| `💾️store` (1) | proven | Asks within the 2 s in which the answer of the ground check is remembered. The test has a movable clock now and is green |
| `🛑️apply-guard` (2) | failure proven, cause open | Time-out on both |
| `🛡️resilience` (2 to 4) | failure proven | Bounds of `lost/` and logs: time-out on both. "Failed last chunk of a copy": red now and then on both, cause open |
| `🏁️race` (7) | failure proven, cause open | The same 7 cases red on both; one waits out its 300 s |
| `🎣️tiers/blind-policy` (1) | proven | Expects 1 and 2 to reach a minimum of 32 |
| `📣️event-kinds` (1), `📣️stale-report` (1), `🕳️blind-journal` (1), `🖼️fixed-images` (1) | proven | Undeclared event kinds; a constant sought in the wrong file; imports nothing exports (`contentRunsV1`, `attachCasVolumeV1`) |
| `🔒️boot-schema-reads` (1), `🛡️named-starts` (1), `🪟️hidden-spawn` (1), `🧭️addresses` (2) | proven | Scans of the source text; the finds are the same on both apart from shifted lines, the chain adds none |
| `🕸️mesh` (1), `🚨️emergency` (5), `🥾️real-module` (2), `🧯️audit-contract` (1), `🧯️reaping` (1), `🚒️edit-health` (1) | failure proven, cause open | The same cases red on both |

## Needs something the copy lacks

Nothing is left in this group. `relocate` stood here first; that was wrong, it is in the first table.
