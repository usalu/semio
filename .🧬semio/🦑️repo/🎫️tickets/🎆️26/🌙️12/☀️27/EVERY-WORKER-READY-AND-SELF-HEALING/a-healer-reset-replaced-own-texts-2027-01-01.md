# 🩹️ The resets ordered by our own healers replaced own texts (1 January 2027)

## Answer
**g1-m22 was not killed by lack of memory or by a person: a healer on g1-m08 ordered a reset (`rebaseline`). The same happened to g1-m15 by a healer on g1-m03. Together 190 own texts that no journal knows were set aside in the minutes after.** Ordinary restarts ordered by healers show no such wave.

## Proof
| When | Order | On | By | Never-sent texts set aside in the 15 minutes after |
|---|---|---|---|---|
| 29 Dec 02:29:08 to 02:29:28 | `rebaseline` | g1-m22 | g1-m08 | **89** (exit 137 at 02:29:28, new start 02:29:31) |
| 29 Dec 22:30:15 | `rebaseline` | g1-m15 | g1-m03 | **101** (22:35 to 22:38; its sync runs since 22:30:17) |
| 28 Dec 00:33:49 | `rebaseline` | g1-m08 | g1-m22 | 3 |
| 27 and 31 Dec, six times | `rebaseline` | g1-m12 | g1-m03, g1-m20 | 0 (sync off there) |
| 29 Dec 10:07, 10:20 | `restart-replica` | g1-m08 | g1-m22, g1-m01 | 4, 1 |
| 30 Dec 17:16 | `restart-replica` | g1-m06 | g1-m16 | 0 |
| 27 Dec 03:24:58 | `restart-replica` | g1-m06 | g1-m16 | 339, but the wave had begun at 02:55, half an hour before |

Sources: the healers' own records (`/Users/Shared/semio-store/v1/fleet/heal/audit/`), the log saved from g1-m22 at 02:31, `set-aside-since-2712.json`. `report-2026-12-28.md` named the reset already; I had overlooked it when I wrote of a "new start".

Why the healer did it: the sync's turn took over 10 minutes and it had been restarted once before.

## What it means
- A reset makes a Mac equal to the fleet's state. On a Mac with unsent work that replaces own texts, and a slow sync is enough to set it off.
- It can happen again at any time on the Macs without a pause: of those with unsent work g1-m01, m02, m07, m08, m10, m12, m18, m21 and m22. g1-m03, m06, m11, m15, m16, m17 and m20 are paused until 10:22.
- The pause needs the user's yes (`healer-pause.py`).
- Other large waves have no healer's order beside them: g1-m03 on 27 December (4,174 in 45 minutes), g1-m06 the same night, 31 December 06:13 to 06:22 on four Macs at once, and 14:48 to 14:50 on g1-m02 and m08 (our lock landings). Their causes are not looked into here.

## Guard
`new-start-guard.py` (since 03:26, 48 hours) sees every new start of a sync within seconds, lists what it sets aside for twelve minutes and secures it.

## The pause since 03:29 (added 03:31)
- Set by the coordinating session on the user's standing word, as it says, for 16 Macs: g1-m01, m02, m03, m06, m07, m08, m10, m11, m12, m15, m16, m17, m18, m20, m21, m22. **It ends at 15:29.** Way back: `python3 healer-pause.py release <names>`.
- **Does every healer read it?** Read: the healer asks for the lease in `healAcquireLeaseV1` at the two places where it orders something (the restore round with `rebaseline`, and every planned step), and "held" stops it. The text of 21 December (d9a463a0f42), which the running syncs carry, has the same two places. Measured: 03:29:01 to 03:29:18 five attempts of g1-m02, m10, m16 and m21 on g1-m03, m06, m15 and m20 ended with "held". All five were `collect-disk`; a held `rebaseline` has not been seen since 03:29, but in the records since 27 December there are seven.
- What it does not stop: a Mac's own watchdog, a reset the Mac orders for itself, a person.
- `hang-bell.py` rings when files wait and nothing moves for 20 minutes, when a pause changes or ends within 45 minutes, and when a healer acts all the same.
