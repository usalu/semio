# Memory admission livelock: grant growth fails after the first retry (2026-12-22)

Blocker: known, `g1-m14-401` "repo cargo loops forever on The parent capacity grant is not in the ledger" (confirmed).

Paths are relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`.

## Root cause

`repo cargo` starts its compiler broker on the first attempt (`scheduler::prepare`) and kept it unchanged for every retry. Each retry is admitted with a new capacity grant and a new size; the broker ignored both. It kept:

- the first attempt's memory allowance (here 2048 MB, although the current grant plan said 4096 MB), so every attempt started with the same 2048 MB;
- the first attempt's grant id as parent of growth bookings. That grant is released with its attempt, so the growth worker found no parent: `The parent capacity grant is not in the ledger`, then it was started again until the wait ended.

Evidence: `native10.1.log` grows a grant before its first retry; `native10.2.log` prints the ledger error 115 times, all after its first retry, and only one `job tokens, memory broker budget` line for all attempts.

The 120 s against the promised 5 min: the compiler wrapper gives up after `tempfailMilliseconds` (120 s) of queueing while Cargo holds its unit locks, and growth waits count as queueing. The broker then sees the client leave and prints "cancelled after 120 s". The 300 s of the growth message are therefore never reached. That bound is intended (free the unit locks); the message text overstates the wait and is unchanged.

Room on the host was not the cause: 6 to 8 GB were available for a 20 MB request that never reached a valid booking.

## Fix (source only; not compiled, not tested)

- `🏃️process/🦀️cargo/🛤️native/🌱️growth/🦀️.rs`: `Account` holds the allowance and the growth port of the running attempt; new `renew` and `base`.
- `🏃️process/🦀️cargo/🛤️native/🛰️broker/🦀️.rs`: new `Broker::renew`; all reads of the allowance go through the account. A unit whose client leaves while it waits for growth now records its known need as a peak hint (only granted or refused units did before).
- `🏗️build/⌨️command/🦀️cargo/🛤️session/🛡️scheduler/🦀️.rs` and `🛤️session/🦀️.rs`: a held broker is renewed with every managed attempt, and the budget line is printed again.

## Not changed

- Charging of long-resident services. The gate already charges an idle `interactive-service` its measured memory plus headroom (`memory.idle`). The services in the report held about half their reservation and are not idle by that rule. Lowering their charge is a change to the guard's memory safety and was not the cause here.
- Sizing of an attempt's first grant. The peak hint of a unit is capped by the measured peak of the selection's class (`selection_peak_hint`), so a new attempt is not guaranteed to start at the largest known need. It does not need to: growth now books the difference.
- "Run it alone": existing rules (`serial`, `alone`) are unchanged. A unit above its grant still needs a booking; compiling it without one would weaken the memory floor.

## Effect on builds

A running `repo cargo` is a compiled binary and cannot take the fix. Until the installed binary is rebuilt: when a run prints the ledger error, restart it (its first attempt grows normally). `repo cargo` does not rebuild itself for a source change; only a contract or schema mismatch or `repo run repo-mcp:install` does. An install (pid 76947, started 18:02) was waiting for host capacity while these files were edited; if it captures them and they do not compile, it fails and the old binary stays.

pid 65721 ended. The following runs failed on CAD source errors, not on memory: `native10.3.log` (`semio-framework-hash` missing in `workspace.dependencies`), `native10.4.log` (`E0004`, `ExprFunction::Overlaps` not covered in `semio-s-artifact-cad-cad-interaction-spec`).

## Tests for the coordinator to run

- `🏃️process/🦀️cargo/🛤️native/🛰️broker`: new tests `a_renewed_broker_books_beside_the_grant_of_the_new_attempt_and_never_the_released_one` and `a_unit_whose_client_leaves_while_it_waits_for_growth_still_leaves_its_known_need` in `🧪️tests/🌱️growth/🦀️.rs`, with the rest of that crate
- `🏃️process/🦀️cargo/🛤️native/🌱️growth/🧪️tests/🦀️.rs`
- `repo` CLI crate: `broker_and_wrapper_must_be_ready_before_managed_cargo_can_start` (new `renewCalls` column in `🛤️session/🧪️tests/scheduler.tsv`)

The new tests have no language-agnostic fixture besides the `scheduler.tsv` rows and no third-party comparison.

## Merge with g1-m15 (19:45)
g1-m15 had fixed the same fault at 14:01: the retained broker is keyed by (grant, allowance) and restarted when the key changes (session, scheduler, `scheduler.json`). Theirs is the fleet head and was adopted unchanged; `Broker::renew`, `Account::renew`/`base`, their test and `scheduler.tsv` are removed. Kept from this fix: the peak hint written when a unit leaves while waiting for growth, and its test. Not compiled or tested.

## Delivery and reinstall (19:44)
Saving m15 bytes back unchanged was held as a stale write (older content of the path; the head was my d8760 put of 19:18). The merged file is m15 plus one module docstring line (902a170fe804), published 19:43 on base d8760; no new stale entry.

Reinstall 26074: four attempts refused for memory (exit 75), the fifth compiled and failed (exit 1): `E0432 semio_framework_replica_journal::faults::finding_text_maximum`. g1-m22 (15:39) had added it to the orphaned `⚙️engine/🚧️faults` instead of the journal crate `📒️journal/🚧️faults`. Ported into the journal crate (69783f34519f, published 19:43). Not compiled; later errors are possible.
