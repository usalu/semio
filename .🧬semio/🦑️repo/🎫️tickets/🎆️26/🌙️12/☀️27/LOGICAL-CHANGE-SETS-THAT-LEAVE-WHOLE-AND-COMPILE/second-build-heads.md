# 🥁️ Second build, point 9: fewer head questions when nothing is new

Stage: `~/.local/share/semio/second-build-heads-stage` (7 files). Base: `speed-keys-2-new-folder`. The four bases that exist are equal to live (compared today). Nothing was compiled or run.

Paths below are under `…/🤝️shared-worktree` (R). Line numbers are those of the base.

## 1. Who reads heads or lists origins in the running loop (read)

"Quiet minute" = nothing new, 23 origins, one of them (g1-m09) with no head and no entry. "Operations" = file calls of the program (stat, open, listing). The store counts more, because every folder on a path is asked again.

| Where | How often | Operations per quiet minute before | Changed |
|---|---|---|---|
| `📒️journal/🔭️rounds/🦀️.rs:15` `read_all`, asked by `⚙️engine/🦀️.rs:283-298`, driven by `🔄️engine-refresh/🛬️follow/🦀️.rs` each follow turn (`🏃️daemon/🦀️.rs:346`, 250 ms) | up to 240 rounds | about 240 listings, 5,500 head stats, 250 head reads | **yes** |
| `🏃️daemon/🦀️.rs:329` `far_jump` → `🗜️compaction/🦀️.rs:147` `joiner_jump_of` | every 30 s | 2 listings, 46 head stats and reads (about 92) | **yes** |
| `⚙️engine/🦀️.rs:399` `refresh_publish_gate` (`attest.json` of each origin in a round) | at most every 30 s | 46 reads | falls to about 25 by itself |
| `🏃️daemon/🛡️fleet/🦀️.rs:42` `watch_store` | every 5 s | 36 listings, about 1,100 reads (attestation, retirement, refusals, again in `lift_drained`) | no (point 9b) |
| own `retired.json`: `🏃️daemon/🦀️.rs:451`; `⚙️engine/🦀️.rs:485` `own_retired` from `🛬️follow:62` and `:211` | 500 ms; each follow turn, twice | about 600 reads | no |
| `🏃️daemon/🦀️.rs` store probe | every 1 s | 60 stats | no |
| `⚙️engine/🦀️.rs:865` `rebaseline_caught_up` (reads all heads) | only during a reset, a lag repair or a pending breach: compare sweep each turn (`🔬️compare:82`), publish (`📮️publish:473`), `🛬️follow:211`, `⚙️engine:553` | 0 | no |
| `🔄️engine-refresh/🧾️proof:24,196`, `🩹️rejudge:82`, `⚙️engine/🧾️proof:164,194` | only while a proof, refold or re-judge runs | 0 | no |
| `⚙️engine/🦀️.rs:261` own head, `read_newest_snapshot`, `compacted_origin` | at start | 0 | no |
| `📮️publish:113,1236` | first start; when publishing | 0 | no |
| `🩺️report`, attester | no head reads, no listing found | 0 | no |

## 2. What was changed

- `📒️journal/🔭️rounds/🥁️rhythm/🦀️.rs` (new): the small pure piece. From the last look and the new one it chooses the origins and the pause.
  - All origins: the first round, once a minute, and whenever the look at `v1/heads` fails or finds nothing (then the pause stays 250 ms).
  - Otherwise only: no entry, entry changed, entry ahead of the cursor, or last read failed or stopped at its limit.
  - Pause: 250 ms after a changed look or a read event; else doubled up to 2 s; none while a read stops at its limit (as fast as today).
- `📒️journal/🔭️rounds/🦀️.rs`: the reading thread takes one look, reads what the rhythm chose, and waits the pause. `read_all` (the synchronous path of tests and tools) is as before. A new origin with an entry is read without a listing; the listing is made only in the all-origins round.
- `📒️journal/🧬️schema/🔣️.json`: `roundPauseMilliseconds` 250, `roundIdleMaximumMilliseconds` 2000, `roundFullMilliseconds` 60000.
- `🗜️compaction/🦀️.rs`: the jump look takes heads from the flat copies, `head.json` only for an origin without one.
- `🏃️daemon/🦀️.rs`, `⚙️engine`, `🛬️engine-follow`, `📮️publish`: **not touched. No lines to join.**

## 3. Questions per quiet minute (computed, not measured)

| Head and origin questions of the reading rounds | before | after |
|---|---|---|
| As the test counts them (look, listing, single origin) | about 5,800 | about 84 |
| File operations | about 6,000 | about 120 |
| Estimate in the store's terms (3 per look, 4 per single head) | about 22,000 (the page's figure) | about 300; about 185 without g1-m09 |

The third line is an assumption. **"Under 200" holds for the test's count, not surely at the store**, as long as g1-m09 has no head and no entry and is asked every 2 s (rule 3). Only the count on the hub decides.

The whole sync is far from 200: `watch_store` and `retired.json` above remain (some thousands).

## 4. Who relies on the fast rhythm (read)

- **No lease, heartbeat or watchdog** depends on it. The attestation has its own 5 s thread (`🛡️fleet`), the stall watchdog (20 min) watches the loop, not the reader.
- **Latency:** the promise is rule 2 (at most 2 s). `latency.applyMs` in the attestation will rise by up to about 2 s. No gate on it was found in the Rust code; the TypeScript readers were not searched.
- **Quarantine of a corrupt line** needs 20 turns and 10 min. 20 turns are now at least 40 s, so the 10 min still decide.
- **Fleet judgement:** attested cursors can be up to 2 s older.
- **Tests that use the reading thread:** `⚙️engine/🧪️tests/🦀️.rs` near lines 277, 1610, 1774, 2771, 2944, and the daemon test `🧪️tests/📡️.rs`. By reading, their time limits are far above 2 s, and a backlog gets no pause.

## 5. Tests

- `🔭️rounds/🧪️tests/🧫️fixtures/🔣️.json`: language-neutral rounds (first, quiet, doubling, change, failed read, limit, new origin, no look, minute check).
- `🔭️rounds/🧪️tests/🦀️.rs`: a real store behind a counting shelf, a clock of its own, no waiting: quiet minute under 200; new entry and pause; two entries and `._` files; origin without entry; unreadable and absent folder; old entry found by the minute check.
- `🗜️compaction/🧪️tests/🦀️.rs`: the jump look without `head.json`. This one fails on the base at its assertion.
- The rounds tests cannot compile on the base (new interface). So no red run exists for the 200 limit.
- **Not run:** everything. No third-party library checks the outputs.

## 6. Doubts

1. **First file can take longer than 2 s:** the entry comes 0 to 1.5 s after `head.json`, plus 2 s pause, plus up to 250 ms until the loop takes the round: about 3.8 s at worst. A longest pause of 1 s would cost about 30 more looks a minute. Rule fixed at 2 s, so left.
2. **Order between origins:** if B wrote over a file of A and B's entry shows before A's, B's put is read a round before A's. Today's rounds have the same race, but a shorter one. B with this program sees A by its entry, so the case needs a B that reads `head.json` directly. Not proved harmless for the stale-put holds.
3. An origin whose program stopped writing entries but left an old one is read only once a minute.
4. If the store did not change the folder's time on a new entry, `read_flat_heads` would serve its memory for up to 10 s.
5. A reset that stays open still reads all 23 heads on every turn of its sweep (`rebaseline_caught_up`). Left as it is: a left-over entry ahead of the real head must never block or open the lift.
6. **9b not done.** Of what needs the fleet view within 5 s, I read only the canary limits (fresh 60 s, wait 120 s, turn 300 s, canary 60 s, `🚦️canary/🦀️.rs:14`). A pause of 20 s looks safe for them; the thresholds of `judge_fleet` and `lift_drained` were not read.
7. **Twins not changed:** `📒️journal/🟦️.ts`, the TypeScript daemon loop in `🔁️replica/🟦️.ts`, `jumpIfFar`. No shared fixture forces it.
