# 📊 Resource Use Check (12/05 18:40)

| Resource | Measured | Verdict |
|---|---|---|
| CPU (10 cores) | load 36 / 44 / 42 | oversubscribed ~4x; more local work only slows the train |
| RAM (32 GiB) | 56% free | headroom back (swap use fell from 73.8 GiB to 5.1 GiB after proof slots and orphan kills) |
| Proof slots | 3 of 6 used | spare capacity for light proofs |
| Agents | F4, PV3 (+PV1 just finished) | deliberately few: each heavy agent adds CPU load to a saturated host |
| Land train | BATCH_MAX 6; B160034 landed 6/6 at 18:30; FX20 (repo-cli compile fix) landing now | serial; the main throughput limit |
| Fleet (~50 machines) | idle for remote execution | **largest unused resource**: the cache sidecar answers 503 Busy, so every gate runs locally |

## Why not more agents
The host is CPU-bound, not agent-bound. The top consumers are the land gates themselves (bun 220% CPU, 5.3 GiB). Extra Sonnet lanes doing builds or tests would compete with those gates and lengthen each land.

## The real lever
CB1b → CB2b fix the sidecar Busy refusals (78.5% → 5.1% refused in their proof). Once landed, gates run on the fleet and local load drops. Their `after` chain (FO1d → HR1c → FS2c/N5f) is a genuine file chain, so it cannot be skipped. It is at queue positions 15–34 behind FX20, and PV3 is pre-proving it so no stage in it is refused.

## Actions
- Keep heavy work at 6 proof slots; use agents only for light, read-only work while CPU stays above ~20.
- After FX20 lands, restart the runner between lands so TG2's edits take effect.
- Once CB1b/CB2b land, raise agent count and BATCH_MAX, because the gates will then run remotely.
