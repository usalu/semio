# Refused named asks: 2026-12-23 evening against 2026-12-24 morning

Method: `offload-saturation-stage-cargo-remote.ts` asks ready workers one by one (named asks, 3584 MB) and every refusal is counted by the reason it names. These are asks of one probe on the hub, not all traffic of the fleet.

| reason | 23rd, 21:40 (140 asks, ~40 min) | 24th, ~06:50-07:45, live client (120 asks) |
|---|---|---|
| memory: headroom / memory / physical | 84 | 33 (16 / 12 / 5) |
| scheduler status withheld (credential hold) | - | 40 |
| no registration | 4 | 15 |
| replica cut missing (`no-cut`) | 5 | 10 |
| queue timeout | 6 | 10 |
| checkout not serving | 23 | 1 |
| cooling / draining | 18 | 5 |
| silent | - | 4 |
| other | - | 2 |

Excluding the hold (80 asks): memory 33, no registration 15, then replica cut and queue with 10 each.

## Fixes

| cause | change | measured |
|---|---|---|
| queue | a named operation waits in its worker's queue for the declared budget (was 8-30 s) | side by side over the same period: live client 10 of 80, staged client 0 of 61 |
| replica cut | a missing cut is waited for, at most 30 s | paired probe 07:46-08:16 (asks outside the hold: live 20, staged 4): no `no-cut` on either side, so this change has no measured effect yet; `queue` 9 of 20 live, 0 of 4 staged |
| memory | `cargo check` asks 6144 MB, which no worker has free: peaks in `offload-saturation-cargo-peaks-2026-12-24.md` | open |

Stage: `~/.local/share/semio/named-queue-wait-stage`, folder tests 70 pass / 7 fail (the same 7 fail on live). Type check: no new error.

## Credential hold (blocker g1-server-1373)

One refused cache read held every signed read of the hub, so the scheduler's `/status` was withheld and every named ask failed. It cleared by itself after about ten minutes. Refusal holds are keyed by request kind, not by server.

## Demand

See `offload-saturation-demand-2026-12-24.md`.
