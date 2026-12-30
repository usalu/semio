# 📎️ Small writes per event in our services (29 December 2026, 03:00)

Why: one append to a file costs a memory page of 16 KB, however short it is. Own trial, 3,000 each: append of 90 bytes 16,683 bytes logically, of 1 byte 16,417, a time stamp (`utimes`) 629. Physically the system merges some of it.

Found and repaired in stages: `client-counters` (one byte per cache answer), `cas/store` (a ledger row per blob read). By an agent's search, read only, the rest:

| Writes a minute | Mark | Place | What |
|---|---|---|---|
| about 260 | read | `🏃️process/🏗️build/📈️metrics/🟦️.ts:175` | metrics rings: a row and a stamp each second, two collectors |
| about 240 | estimated | `unit-cache/🔒️lock/🟦️.ts:93,226`, `🧵️lane/🟦️.ts:140` | `utimes` every 2 s per holder |
| about 210 | read | `remote-execution/🛰️sidecar/🟦️.ts:277` | seven service records, every 2 s |
| up to 120 | read | `remote-cache/🧾️provenance/🟦️.ts:126` | already batched, 1 s |
| about 100 | read | `metrics/🛰️collector/📤️publication/🟦️.ts:74` | rings for the fleet, every 5 s |
| about 84 | read | `shared-worktree` sidecar leases | seven, every 5 s |
| about 60, at most 600 | estimated | `remote-cache/🎟️claims/💽️journal/🟦️.ts:62` | claims, batched over 100 ms |
| 60 | read | replica supervisor | `beat.json` every second |
| 60 per waiter | read | `host-capacity/🎫️gate/🟦️.ts:523` | `utimes` at every poll |
| per cache read, about 1,000 a second | measured rate of the reads | `remote-cache/💾️store/🟦️.ts:267,412` | `utimes`, no throttle: about 1 MB a second by the trial, not measured there |
| below 60 | mixed | warden state, daemon status files, unit events, lookups, uploader, pins, offload | |

Together about 1,500 writes a minute, roughly 0.4 MB a second: small against the two repaired (scheduler about 3, ledger about 10 MB a second). First to do later: the unthrottled time stamp of the cache; service records and rings every 5 s instead of 1 to 2 s.
Not cleared: `.cache/f/held-stale.jsonl`, 76 MB, no limit seen.
