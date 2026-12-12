# Lane CTL: cargo test on the shared store + lend_lane parity (12/11)

## Done
- `repo cargo --store=shared --configuration=prototype -- test -p semio-framework-capacity-decision` ran to the test phase at ~15:50: it compiled, linked and executed the lib test (`light_lane::shared_light_lane_cases` ok), `allowance`, `charge` (all ok) and `install-priority`. The ledger error "Owned single-link file on the selected volume required" did NOT reproduce. It is raised by `Workspace::observe_owned_file_bytes/ranges/observe_append_only_lines` (`📁️filesystem/📝️workspace/🦀️.rs` l.447/468/508) when a single-link, same-volume record (capacity ledger row, graph reservation journal, custody generation file) has link count != 1. Every callsite reads ledger/journal records, none reads cargo test binaries, so the hardlinked-test-binary theory does not hold; the cause was a transient ledger/journal record (hardlinked or replaced mid-observation by a peer or the replica). No code change made for it; no root cause provable from a non-repro.
- Reading `lend_lane` (Rust, `📏️decision/🛤️light-lane/🦀️.rs`) against `lendHostLaneV1` (TS) line by line: same loan-active branch (small admitted non-lane rows become `queue-order` waits), same no-loan guards (small waiter, lane unused, small grant), same head choice (first `wait`/`memory` row, not `lent`), alone/patient rule, full evaluation, `lane-loan` reason + trace `{spareMegabytes,ahead,rule}`, other rows keep their earlier admit else become `queue-order`. No discrepancy found.
- There were NO lane-loan fixtures anywhere (the TS doc pointed at a missing `🎟️lane-loan/🟦️.test.ts`). Added a new suite `host-capacity/🧪️tests/🎟️lane-loan/`: `🧫️fixtures/🔣️.json` (9 cases), independent Python oracle `🐍️.py`, TS test `🟦️.ts`, Rust test `🦀️.rs` (registered as `[[test]] lane-loan` in `📏️decision/📦️packages/🦀️rust/Cargo.toml`). Fixed the `@see` in `📏️decision/🟦️.ts` to the new path.
- The earlier TS failure on "idle lane, nothing runs" (PRM's note) was my first fixture numbers (need 2000 fit the lane view, so no loan was needed); fixed with need 5000 against whole spare 6952 / lane spare 4904 (spare = available - floor - unused lane; the oracle models that).

## Verified-by
- TS: `repo test-file -- .../🎟️lane-loan/🟦️.ts` passed twice (27 expects, 15:15 and 15:29) on live snapshots, including after PRM's restored hunks.
- Python oracle run by hand: borrower heavy-a in cases 1 and 5, queue-order for light-a in case 8.
- Rust: `cargo test -p semio-framework-capacity-decision --test light-lane --test lane-loan` both ok (16:10, shared store); earlier run: lib, allowance, charge ok.
- Existing `🛤️light-lane` fixture case "heavy requests cannot consume the lane" failed on BOTH twins since the loan landed (alone head borrows the idle lane at once, as designed); changed the case to a young head behind a running heavy grant (grant 1500). TS and Rust pass again.

## Not done
- Capacity queue waits were 35-45 min per cargo run on this host.
- `install-priority::a_loaded_host_cuts_an_ordinary_request_but_never_the_install_request` FAILS (left Some(1), right Some(6), `🛠️install-priority/🦀️.rs:80`): not mine; a peer's in-flight change to `🎫️queue/🦀️.rs` `admit` (`state.load` no longer keeps the load for `install` requests, cpu sum no longer skips idle grants). Owner of that queue edit must restore or update the test.
