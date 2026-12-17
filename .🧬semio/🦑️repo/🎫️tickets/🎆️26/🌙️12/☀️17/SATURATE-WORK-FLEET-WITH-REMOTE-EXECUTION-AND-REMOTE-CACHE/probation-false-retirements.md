# Probation False Retirements (2026-12-17)

## Findings (store evidence: `.cache/f/held-stale.jsonl`, `retired.audit.jsonl`)
- Judge: `probation_put_verdict` / `probationPutVerdictV1` (tiers) called from `refuse_retired_puts` + `confirm_breaches` (engine) and `refuseRetiredPuts` + `confirmBreachesV1` (replica TS). A put on a path with a head is a breach unless identical, base == head, or base held.
- g1-m01, g1-m08 batches: hundreds of puts with `base:null` (blind overwrite after a rebaseline/snapshot) or Cargo.lock bulk puts at one wallMs on stale bases. g1-m10/m11/m13: one Cargo.lock / ordinary source file put with a non-null base that was no longer the head (lost last-writer-wins race), so a legitimate concurrent edit counted as a breach.
- g1-m04: `.git/objects/..` loose objects. They are replicated by design; a loose object has the same path for the same object id, but its zlib bytes may differ (repack/gc), so "differs from head" is meaningless there. Not a watch-ignore leak.
- "stays retired until a person" records were written by peers running pre-change code (m07, m16, m17, m14, m15 digests differ); current source writes `autoLift`, and the struck-breach lift is added by a concurrent change (tiers `breach`, `struckMinimumRetiredMilliseconds`, daemon `lift_drained` lifts any `probation:` record).
- Cargo.lock rewrites: the repo cargo wrapper adds `--locked` (`lockedCargoArgumentsV1`, landed 13:07 today); the early breaches (12:12 and earlier) predate it. One unwrapped call remained (`cargo metadata` in verify rust-warnings): now `--locked`.

## Changes
- Schema `ProbationPutCase.guarded` (tiers): a put or delete with a non-null base from an origin that attests a publish level >= `PublishFloorPolicy.minimumPublishCode` (its publisher refuses stale puts itself) is admitted; the ordinary fold settles the clash. Blind overwrites (`base` null) and stale bases of unguarded origins stay refused (true stale-publisher protection).
- Paths under `.git/` and `.cache/f/` are never judged by probation (engine `content_addressed`, replica `contentAddressedV1`).
- `rust-warnings` verify: `cargo metadata --locked`.
- Tests: 3 new vectors in tiers fixtures (guarded stale base admitted, unguarded refused, guarded blind refused); TS (441 pass) and Python (210 vectors) twins pass; Rust twin updated (`row["guarded"]`) but could not be compiled here: repo binary is stale against the checkout tool registry (`stale-binary-contract`, reinstall failing). `🚷️retired-puts.ts` has 3 failures in `publishOnceV1` on the retired-origin path that this change does not touch (not attributed; recheck once the tree is quiet).

## Open
- Daemons keep their old code until restarted (digests unchanged after 16:30; `restart-replica` on g1-m04 kept its pid). The fix is live per worker only after a real daemon restart/rebuild; peers on old code can still retire. Re-lift retired origins (`retire <origin> --undo`) only after that, otherwise the old judges re-retire them.
- Retired now: m01, m04, m05, m06, m10, m11, m13 (m01/m05 by old-text records; auto-lift needs the new daemon).
