# 📉️ Lost file events by machine (29 December)

Two readers on one fresh folder, two rounds of 120 new files each. Test: `event-loss-CHECK-ONLY-stage` (never lands).

| Machine | Time | Load | Not reported within 15 s | Never within the waiting time | Middle | Slowest that came | `fseventsd` |
|---|---|---|---|---|---|---|---|
| g1-m21 (healthy) | 16:26 | 6 to 8 | 0 of 240 | 0 (2 min) | 8 to 11 ms | 19 ms | 7 MB in memory, 5 days 20 h |
| hub | until 14:08 | 94 | 100 of 240 | 99 (2 min) | 1.3 to 2.7 s | 105 s | 21.5 GB whole |
| g1-m10 | 12:33 | 5 | 240 of 240 | 237 (about 15 s) | 16.1 s (of three) | 16.2 s | 19.5 GB whole |

**Measured:** the healthy machine loses nothing. **Inferred:** the loss belongs to the ill service. Only one healthy machine was measured.

Full comparison of the tree on g1-m21: 11.5 to 12.0 s in the first run, 13.4 to 15.0 s in the second (388,625 paths, about 70 MB).

**Idea, not built:** before the journal is trusted, write a few files and count what comes back. A machine that loses one does not use the journal and reports itself as ill.
