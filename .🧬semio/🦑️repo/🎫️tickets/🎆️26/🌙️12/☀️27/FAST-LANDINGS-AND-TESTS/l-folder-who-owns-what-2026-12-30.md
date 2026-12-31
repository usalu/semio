# 🗂️ Who owns what below `~/.l` on the hub (30 December 2026, 23:36)

Read only; nothing was removed. Held by: a process of ours has a file or folder of it open now. Sizes are not measured: most files are clones that share their data with live, so a sum of sizes would mislead.

## `~/.l/3f08` (overlays, pool, lanes)

| Folder | Born | Changed | State | Last holder | Held by process |
|---|---|---|---|---|---|
| `c` | 16 Dec 15:46 | 24 Dec 05:29 |  |  | nobody |
| `pool-0` | 27 Dec 12:19 | 30 Dec 20:31 | no marker, `.real` beside it | cache-disk-is-declared-stage, last used 30 Dec 20:25 | nobody |
| `pool-0.real` | 30 Dec 20:30 | 30 Dec 20:31 | no marker |  | nobody |
| `pool-1` | 27 Dec 18:21 | 30 Dec 15:43 | no marker, `.real` beside it | typecheck-stage-changed-files-only-stage, last used 30 Dec 15:43 | nobody |
| `pool-1.real` | 30 Dec 15:43 | 30 Dec 15:43 | no marker |  | nobody |
| `pool-2` | 29 Dec 09:29 | 30 Dec 22:55 | finished | joint-types-3-CHECK-ONLY-stage, last used 30 Dec 23:01 | nobody |
| `pool-3` | 29 Dec 06:42 | 30 Dec 23:06 | finished | next-binary-rounds-stage, last used 30 Dec 23:16 | 18277, 41724, 41744, 41746, 41747, 41748, 41749, 41750, 41751, 42936 |
| `s` | 16 Dec 15:19 | 30 Dec 22:27 |  |  | nobody |
| `st-agent-0930a1` | 27 Dec 02:29 | 27 Dec 04:20 | finished |  | nobody |
| `st-agent-14aee6` | 26 Dec 08:12 | 26 Dec 08:25 | finished |  | nobody |
| `st-agent-29cbab` | 26 Dec 10:39 | 27 Dec 03:58 | finished |  | nobody |
| `st-agent-362ec0` | 26 Dec 18:41 | 26 Dec 19:02 | finished |  | nobody |
| `st-agent-6609d1` | 27 Dec 05:24 | 27 Dec 06:07 | finished |  | nobody |
| `st-agent-672133` | 26 Dec 23:34 | 27 Dec 00:27 | finished |  | nobody |
| `st-agent-6a875b` | 26 Dec 19:25 | 26 Dec 19:35 | finished |  | nobody |
| `st-agent-6c68bf` | 26 Dec 19:40 | 26 Dec 20:04 | finished |  | nobody |
| `st-agent-75e8be` | 26 Dec 17:53 | 26 Dec 19:42 | finished |  | nobody |
| `st-agent-8191c2` | 27 Dec 05:03 | 27 Dec 05:04 | no marker, `.real` beside it |  | nobody |
| `st-agent-8191c2.real` | 27 Dec 05:03 | 27 Dec 05:03 | no marker |  | nobody |
| `st-agent-94cfa6` | 27 Dec 05:51 | 27 Dec 07:52 | finished |  | nobody |
| `st-agent-966ab5` | 27 Dec 05:41 | 27 Dec 06:17 | finished |  | nobody |
| `st-agent-9fdebe` | 27 Dec 06:26 | 27 Dec 06:50 | finished |  | nobody |
| `st-agent-a246ec` | 27 Dec 05:32 | 27 Dec 05:32 | no marker, `.real` beside it |  | nobody |
| `st-agent-a246ec.real` | 27 Dec 05:32 | 27 Dec 05:32 | no marker |  | nobody |
| `st-agent-a44edd` | 26 Dec 17:26 | 26 Dec 17:44 | finished |  | 66626 |
| `st-agent-a5db86` | 26 Dec 22:05 | 26 Dec 22:15 | finished |  | nobody |
| `st-agent-a90850` | 27 Dec 07:09 | 27 Dec 07:44 | finished |  | nobody |
| `st-agent-a919d8` | 26 Dec 22:54 | 26 Dec 23:03 | finished |  | nobody |
| `st-agent-df5d29` | 26 Dec 19:11 | 26 Dec 19:18 | finished |  | nobody |
| `st-agent-df8a70` | 27 Dec 06:46 | 27 Dec 07:18 | finished |  | nobody |
| `st-agent-f1747c` | 27 Dec 05:19 | 27 Dec 07:44 | finished |  | nobody |
| `warm-0` | 21 Dec 03:31 | 29 Dec 07:36 | finished |  | nobody |
| `warm-1` | 22 Dec 22:31 | 26 Dec 23:44 | finished |  | nobody |
| `warm-2` | 22 Dec 22:35 | 29 Dec 16:50 | finished |  | nobody |
| `warm-3` | 22 Dec 22:42 | 22 Dec 22:47 | no marker |  | nobody |
| `x` | 18 Dec 15:17 | 18 Dec 15:17 |  |  | nobody |

## What probably belongs to nobody (for a decision, nothing removed)

- `st-agent-*`: 23 folders of 26 and 27 December, last changed then. They are overlays from before the pool. Only `st-agent-a44edd` has a lock file held by a process today; look at that process first.
- `warm-0` to `warm-3`: last changed 22, 26 and 29 December, nobody holds them. By name they are the promoter's warm slots; whether the promoter still takes them was not checked.
- `pool-0`, `pool-1` and their `.real`: unfinished, would be laid anew. They stay by word of the main session.
- Not to touch: `pool-2`, `pool-3`, `s` (snapshot lanes `repo`, `repo-3`), `c` and `x` (not examined).

## The rest of `~/.l`

- `oc-anew` (born 30 December 19:17, mine, from the closed clone trials) and `rc-9046` (mine, the real pool copy of tonight): I clear both.
- `fl-day` (27 and 28 December): begins like the short name of my ticket; not examined.
- `133d`, `1f4d`, `2ca2`, `36a5`, `520f`, `6b79`, `83e3`, `bab9`, `c084`, `d864`, `d9cb`, `eaf5`: one entry `c` each, nobody holds them, probably roots of test checkouts; not examined.
- `.snapshot-leases` (5,966 small databases, changed today) and `.r`: in use.
