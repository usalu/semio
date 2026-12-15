# PRB: probation admits fast-forwards (14 Dec 2026)

M = 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree, R = M/🔁️replica

## Done

1. **Rule (schema first).** Under probation a receiver refuses and retires on a put or delete only when it is neither identical to the head of its path nor its fast-forward. Fast-forward = `base` equals the head sha256 (an ordinary local edit or delete of an origin that is in step). Refused: stale base, blind overwrite (`base` null on a path with a head), regressive put (older content on a base that is not the head), delete on a stale or null base. No head (new path) and identical content stay admitted. Deletes were never judged before (only puts); now they are, on the same rule.
   - `M/🎣️tiers/🧬️schema/🔣️.json`: `ProbationPutCase` gained `base`, `sha256` is nullable (null = delete), EN/DE text; `RetirementPolicy` text (EN/DE) says put or delete, fast-forward.
   - Rust `probation_put_verdict(retirement, now, hlc, head, sha256: Option, base: Option)` in `M/🎣️tiers/🦀️.rs`; TS `probationPutVerdictV1(..., sha256|null, base|null)` in `M/🎣️tiers/🟦️.ts`; python oracle in `M/🎣️tiers/🧪️tests/🐍️.py`; fixture `probationPuts`: 7 old rows gained `base`, 9 new rows (fast-forward put, stale base, regressive put with and without base, fast-forward delete, stale delete, blind delete, delete without head, fast-forward after probation).
   - Engine `Replica::refuse_retired_puts` (`R/⚙️engine/🦀️.rs`) and TS `refuseRetiredPuts` (`R/🟦️.ts`) judge deletes under probation too and pass `base`. A retired (not probation) origin's deletes stay admitted as before. Doc of the Rust fn shortened (crate budget, see below).

2. **`.git` replication root cause.** `.git` is intentionally replicated by an allow-list (`gitSharedV1`: HEAD, packed-refs, refs/**, objects/**), CLAUDE.md "`.git` is never shared" describes the git history, not this layer. `refs/codex` and `refs/copilot` are already private (schema `GitPolicy.privateRefs`, TS, Rust policy, python, fixtures), so new puts are never published. The leak was the **Rust delete path**: in `publish_paths` the "file missing" branch published a delete for any path with a manifest Put row and a known file, without `shared(path)`. Old manifest rows of `.git/refs/codex/**` (published before the exclusion) made m12 publish 3 deletes. The TS twin already did `sharedV1 ? ... : forget`. Fix in `R/⚙️engine/🦀️.rs`: a missing path that is not shared is forgotten (`files.remove`), never deleted. Old manifest rows of private refs stay as inert heads (receivers never apply unshared paths: `follow` checks `shared`); no migration.

3. **Tests.**
   - Fixture vectors (above) run by Rust tiers test, TS tiers test, python oracle.
   - TS scenarios `R/🧪️tests/♻️retirement-lift.ts`: existing probation test now moves the head with a third origin before the stale put (the old stale put had base = head, now a fast-forward); new test: fast-forward edit admitted, fast-forward delete admitted, stale base retires, regressive put retires (injected event), stale delete retires (injected event).
   - Rust scenario `R/⚙️engine/🧪️tests/🦀️.rs`: `during_the_probation_a_fast_forward_is_admitted_and_a_stale_base_or_regressive_put_or_stale_delete_is_refused_and_queues_the_origin_for_retirement` (replaces the old test of that behaviour, helper `delete_event_at`) and `the_deletion_of_a_path_the_boundary_keeps_on_the_machine_is_never_published_even_when_the_manifest_holds_an_older_row_of_it`.

4. **Ticket scripts.** `audit-puts.py` judges by the receiver rule (new path, same as head, fast-forward; alarms STALE BASE, REGRESSIVE PUT, STALE DELETE, GIT HEAD CONTENT, OVERWROTE FRESH HEAD, only when base is not the head). `lift-watch.py` retires only on those, matched on the verdict line only (a path containing "DELETE" no longer matches). Replayed on LIFT3's incidents since 00:40: m15 4 puts = 3 new path + 1 fast-forward, m12 10 = 7 new + 3 fast-forward (the three codex deletes), m03 293 = 165 new, 126 fast-forward, 2 STALE BASE (real, the old authorizers/selection tests).

## Verified by
- TS: retirement-lift 3/0 (was 2), tiers 298/0 (was 289), python oracle tiers 0 mismatches (system python, jsonschema), audit-puts replay above.
- NOT run: Rust (no cargo: FLIGHT 80 has no LANDED line). Written unrun: `probation_put_verdict` signature, the engine arm, guard line, both new engine scenarios, tiers Rust test call. Need `check -p semio-framework-replica-tiers --tests`, then `-p semio-framework-replica-engine` (`--test scenarios`), one crate at a time.

## Not done / risks
- Engine crate source budget: non-test engine `.rs` files total 261954 of 262144 bytes (190 bytes headroom, other lanes grow follow/proof/rejudge too). Further engine growth needs a split or trim.
- The retire reason text ("a put of X differs from the head of its path") and the faults text still say "differs from the head"; still true but not the full rule. Not changed (reason strings are matched nowhere, left for a text pass).
- Receivers that run the old code keep the old rule until the install flight; lifting stays pointless until PRB is installed and the receivers are restarted. After install no lift is done by me (brief).
- A fast-forward is judged on the receiver's head. A worker that is behind the receivers (head moved by a third origin) still breaches: correct by design.

## INSTALL REQUEST (PRB)
tiers (schema, Rust, TS, python oracle, fixture, tests), replica engine 🦀️.rs + tests, replica 🟦️.ts (refuseRetiredPuts) + tests/♻️retirement-lift.ts. Needs a flight, native + restart-replica on every receiver. Ticket scripts audit-puts.py and lift-watch.py already updated.
