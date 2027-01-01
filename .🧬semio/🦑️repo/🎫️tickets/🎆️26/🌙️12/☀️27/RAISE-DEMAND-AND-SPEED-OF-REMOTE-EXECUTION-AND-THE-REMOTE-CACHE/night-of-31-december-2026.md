# 🌙️ The night of 31 December 2026 (state 1 January 2027, 00:45)

Written by the coordinating session. Measured unless marked.

## What people gain
| | Before | After | Proof |
|---|---|---|---|
| A component built on a Mac that never built it (stdio-media, same source) | 787 s, 118 units compiled | **165 s, 6 compiled** | g1-m10 00:08, g1-m07 00:38; same file byte for byte. `a-macro-holds-no-lane-path`, live 00:13:58 |
| A question to another Mac (`repo fleet mesh call`) | about 45 s | 1.6 to 5.6 s | live 19:13:12 |
| Small requests on a full 16 GB Mac | up to 2 h behind old services | through within minutes, seen on g1-m16 from 20:12 | memory cure, live 18:55:41 |
| Lent jobs end cleanly, tests of ours run inside a fence, results while they run | no | yes | block, live 21:22:07; no failed start on 17 Macs |
| Compile gate of change sets | not live | live, all four steps, switch off | 19:22 to 23:51:41 |
| Uploads of the slow Macs per round, with our tests on the hub stopped | 148 / 97 / 191 s | 71 / 65 / 83 s (m15 / m18 / m21) | 20:20 to 20:30; cause not proven |

## Found, cure open
- **15,000 to 30,000 questions a second to the hub:** the sync asks `head.json` of 23 origins every 250 ms (read; about two thirds by one comparison). Second build of the new sync.
- **Forgotten files:** one failed publishing step drops the whole waiting list (log of g1-m18, 18:53:48). Second build.
- **`fseventsd` 12 to 20 GB on g1-m16, m15, m11.** Needs the user's password.
- **Growing of a lent booking fails always** (`InvalidData`); with `remote-exec`.
- **Leftover folders on 17 Macs without a deletion in any journal** make the list tool write an old hub list.
- **194 test suites publish into live's store of the promoted tool.**

## What did not hold
- Memory figures for plans (2.0 to 2.5 GB, half of it after the repair): measured with other settings than live's; called back at 22:00.
- 540 GiB of empty images; 153 GiB of content store: both far too high.
- "The Macs read in order": they read newest first, plan by plan.
