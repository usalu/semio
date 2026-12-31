# 🕳️ A call that "fits" does not start (g1-m10, g1-m18)

30 December 2026, by reading published records and source, and by replay on the hub. No worker was asked; nothing was ended.

## Answer in short

- **"fits" is not the waiter's own verdict.** The publisher judges the queue with live's TypeScript and live's policy (floor 15 %). The waiting program (native, inferred from 3 programs holding 22 MB) judges for itself.
- **A floor of 20 % reproduces both standstills.** It is a candidate, **not proven**. On m10 it needs one more condition that no record publishes.
- **Neither pending stage cures it.**

## How an older native program can end up with 20 % although the checkout says 15 %

`🌡️host-capacity/⌨️command/📜️contract/🦀️.rs` (commit of 22 December 03:05): `served(root)` uses the checkout's policy only if the checkout's schema keeps the compiled ledger contract, the policy has every compiled key with the same kind, and validates. Otherwise it **silently** uses the embedded copy: floor 2000 basis points, lane 2048 scaled to 1024 on 16 GB.

- Checked: live's policy has every key of the embedded policies of 21 December 00:17 and 22 December 03:05 and 16:01. The key test does not fail.
- Not checked: the schema contract test (it needs the old compiled reader).
- Against it: the hub's fleet build of 22 December (f13dd8) does take live's policy (measured, `native-trial-result-2026-12-30.md`). m18's copy was built on m18 on 22 December 11:21; m10's build is unknown. Neither is that build byte for byte.

## Arithmetic (exact, from the published room G)

Both floors leave the same lane and charge, so a 20 % program sees G − 819 MB.

| | needs | published G | seen with 20 % |
|---|---|---|---|
| m10 | 1152 | 1077 to 1737 | 258 to 918, never enough |
| m18 | 1632 | 1620 to 2060 | 801 to 1241, never enough |

## Replay (live's TypeScript decision, room calibrated to the published G)

Ledgers rebuilt from `waiters.json`, `grants.json`, `host.json`: the eight listed grants plus the rest as one interactive service. Script: hub scratchpad `m10c.ts` (not kept). This is not the old Rust.

| Policy | m10 first | m10 with one working grant | m18 first |
|---|---|---|---|
| live (15 %) | admit, fits | admit, fits | admit, fits |
| embedded 22 Dec (20 %) | admit, **override** | wait, memory | wait, memory |
| small-calls stage | admit, fits | admit, fits | admit, fits |

m10 is held only if the override is unavailable: a working (non-service) grant runs, or a grant already admitted by override exists. m10 has a ninth grant that is not listed (1024 MB reserved, 140 to 160 booked); its operation is not published. It may be that grant.

## The five candidates

- **a) other floor:** the only one that reproduces both from published figures. Not proven.
- **b) second lane rule:** excluded. Replay admits; services overflow the 1536 MB interactive reserve, and the general budget stays above 9 GB. The Rust gate skips it for override.
- **c) turn order, heavy rule:** excluded. The call is first; 1152 and 1632 MB are far below half the machine.
- **d) freshness, disk, swap, fence:** warden calm and not holding on both (mode enforce); swap-out near 0; new service grants were admitted on m10 while it waited, so the ledger is written. A stale sample inside the waiter cannot be seen from outside.
- **e) caller no longer looks:** the Rust loop is `attempt`, then `thread::sleep` in 25 ms steps up to the poll time, for ever. No wake-up and no timer that could be lost; a sleeping or paused machine resumes it. It touches its waiter file at each turn. Only a blocking sample or lock call could stop it; none seen in the source read. Not proven either way.

**Also not excluded: the loan check.** The Rust gate (`🚪️selection/policy.rs`, `pick`) asks a second, "unloaned" evaluation when any grant is lent, held, handed over or quiet, or a queued transition would be served; if that differs it waits (`Wait::Loan`) while the plain decision says admit. The publisher does not know this rule. The replay's unloaned run agrees with the full one, but the lent marks are not published.

## The pending stages

- **a-far-head-is-not-passed-for-ever:** no effect. Nobody passes these two; they do not admit themselves.
- **small-calls-have-their-lane:** no effect on a program that judges with its embedded policy. On a reader of the new policy it leaves **less** room while only services run: today the services' grants already fill the 1024 MB lane, so nothing is withheld; with a lane of 256 MB they no longer count as small and 256 MB are withheld (replay: m10 1523 → 1267, m18 2383 → 2255 for the full evaluation).

## What would cure or prove it

1. **Prove:** the floor each worker's own `repo capacity status` names (3276 MB or 2457 MB on 16 GB), and the grant rows with `lentSinceMs` and `admission.reason`. One small read-only operation, or two more fields in the published records: the waiter's own floor and reason, the grants' lent and override marks.
2. **If 20 %:** renew the `repo` command on those machines (held today). Independently, a program that falls back to its embedded policy should say so in its waiting line and in the published record.
3. **If 15 %:** look at the loan check and the override condition with the two fields above.
