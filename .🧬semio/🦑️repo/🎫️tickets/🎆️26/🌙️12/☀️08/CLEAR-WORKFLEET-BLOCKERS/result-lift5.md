# LIFT5: lifts after flight 82 (14 Dec 2026, 12:09 to 12:25)

## Outcome
No worker could be kept in service. Every lift was undone within 1 to 7 minutes by a SPURIOUS retirement written by a receiver that is not synchronised (or is retired itself). Puts of the lifted workers were audited clean each time. All four are retired again WITHOUT autoLift (`sw-retire.ts <o>`, 12:23) to stop a lift/retire/resync flapping (autoLift records of m06 would be lifted by the server every 10 min, each lift forces a rebaseline of 356k rows).

| worker | before | action and timings | after |
|---|---|---|---|
| m03 | retired by g1-m06 12:05:20 (9 s after a fresh probation 12:05:11; an earlier probation 10:00:59) | server autoLift 12:15:23 (record had autoLift from m06); retired again 12:15:48 by g1-m15 (mid-rebaseline) | retired (my retire 12:23) |
| m15 | retired, lift-check ALL MET | probation 12:13:20; rebaselined 12:13 to 12:20; retired by g1-m06 12:19:45 (`bim-progress-0035.md`) | retired |
| m14 | ALL MET | probation 12:13:26; retired by g1-m06 12:18:03 (`Cargo.lock`), 4.6 min | retired |
| m12 | ALL MET, disk 31.49 GiB (floor 24) | probation 12:13:28; retired by g1-m06 12:19:24 (`missing-exports-1214.md`) | retired |
| m08 | gate old (verbs `log`, `free-disk` unknown), disk 19.7 GiB < floor 24 GiB, `collect` freed 1.7 MiB only (old policy), activity stage `sync-paused` (sync disabled, 36864 of 1.1 M rows), not synced | not lifted | retired, needs person (operator-actions-1212.md M08) |

Audit of puts after each lift (audit-puts.py, receiver rule with held ledger): m03 23 (21 fast-forward, 2 new path), m14 76 (74/2), m12 13 (12/1), m15 93: 2 flagged STALE BASE (`replica/tests/older-copy.ts` and its fixture, base 0dc59da0 = m15's own put of 13 Dec that receivers hold as retired-origin held put with no recorded head: the pre-HLD held-put gap, a genuine residual risk for the next m15 lift; every other put clean). m03 earlier window since 10:00: 62 puts were held by the server as `probation` 10:02 to 11:55 (old code, no `head` in the rows), that is before flight 82; they are covered by HLD's sweep only for holders that republish, and m03 was retired, so they stay unreasserted until it is lifted.

## Root cause (product)
1. A receiver judges a put against ITS manifest head. A receiver whose register is incomplete (rebaselining after its own lift, seeding, applying a backlog such as m06 apply 21k of 217k rows) has a stale head, so the first edited path of any lifted worker is a "differing put". `refuse_retired_puts` then queues `probation_breaches` and the daemon writes `retire_after_breach` without checking that the receiver is itself fit to judge. Observed: m06 (retired itself, apply stage, 6 retirements this hour, record text of an older writer, `autoLift: true`) and m15 (mid-rebaseline) retired m03/m12/m14/m15.
2. Because the breach record from m06 carries `autoLift`, the server lifts it again after 10 min cooldown, which forces another rebaseline: a flapping loop.
3. Simultaneous lifts make it worse: every worker that rebaselines judges the others with a partial manifest. Lift ONE worker at a time and only while no other worker is rebaselining and while m06 does not judge.

## Fix (schema-first, both twins, tests green; flight needed)
- Rule A, receiver authority (tiers schema `BreachAuthorityCase`, 4 vectors): a receiver that is retired or not `sync_complete` still refuses the put locally but writes no retirement record. Rust `breach_authority_verdict` (tiers), engine `refuse_retired_puts` pushes `probation_breaches` only with authority; TS `breachAuthorityVerdictV1` used in `refuseRetiredPuts`; python oracle in tiers tests. Runs: tiers Rust 25/0, tiers TS 325/0, tiers py 0 mismatches, replica retired-puts TS 6/0. Engine crate not compiled after my edit: crate chain currently broken by another lane's in-progress `older_copy_verdict`/`OlderCopy` (engine-follow imports them, tiers does not define them yet; not mine).
- Rule B, reader authority (attest schema `RetirementAuthorityCase`, 5 vectors): a breach record (`reason` starts `probation:`) written about another origin by an author that is retired itself is not honoured; the reader returns the newest audited record that is not it (the probation of the lift), else the record. Rust `retirement_honored` + `read_retirement` (attest record), TS `retirementHonoredV1` + `readRetirementV1`, python oracle. Protects the fleet against any stale or old judge (m06) without waiting for its code. Runs: attest Rust 22/0 (incl. new vector test and the retired-author read test). Attest TS suite could not load (same foreign tiers import break), unrun.

INSTALL REQUEST (LIFT5): tiers `🎣️tiers/🦀️.rs`, `🟦️.ts`, `🧬️schema/🔣️.json`, tests (`🦀️.rs`, `🟦️.ts`, `🐍️.py`, fixtures); attest `📮️record/🦀️.rs`, `🟦️.ts`, `🧬️schema/🔣️.json`, tests (`🦀️.rs`, `🟦️.ts`, `🐍️.py`, fixtures); replica `⚙️engine/🦀️.rs` (authority), `🟦️.ts`. Precondition: the olderCopy work of the other lane compiles (tiers exports `older_copy_verdict`, `OlderCopy`, `olderCopyVerdictV1`).

## After the flight
Lift ONE worker at a time with `sw-retire.ts <o> probation`, watch 30 min with lift-watch.py, then the next. Candidates in order: m12, m14, m03, m15 (m15 first needs the held-put head gap for `older-copy` checked). m08 and m06 need a person.

## Scratch
`🗑️generated/lift5/` (watch logs, cargo logs): delete at close.
