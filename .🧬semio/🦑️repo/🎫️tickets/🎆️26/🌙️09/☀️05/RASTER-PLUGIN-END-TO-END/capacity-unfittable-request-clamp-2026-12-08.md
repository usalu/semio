# Capacity: a Request Above What the Host Can Give Never Waits for Ever, 2026-12-08

Continues `capacity-reservation-reclaim-2026-12-08.md` and `capacity-head-of-line-2026-12-08.md` (module `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/`).

## Defect

`repo cargo --store=shared --configuration=prototype -- test ...` on the 16 GB Mac printed `[capacity] waiting 376s for cargo: not enough free memory (need 5975 MB; 2912 MB spare ...; the request exceeds the 3482 MB this host can provide now ...)` and never started.

## Root cause

1. **Where 5975 MB comes from.** The learned class of the raster test package reserves one rustc unit at its measured peak: fixed 1536 MB plus 4439 MB for the single job (`📏️decision/🧭️run/policy.rs` `size_cargo`: `per_job_megabytes = variable.max(unit_megabytes)`, with the package peak hint as `unit_megabytes`). The portable TypeScript request builder `boundCargoRequestV1` (`🦀️cargo-grant/🟦️.ts`) additionally marks such a request as shrinkable: `minimumMegabytes` (the learned reservation, 5975) and `floorMegabytes` (the reduced start: orchestrator 1024 MB plus one unit of the subcommand, 2112 MB for `test`). The decision (`relaxedOf` in TS, `relaxed` in `📏️decision/🎫️queue/🦀️.rs`) then replaces the minimum by the floor as soon as everything the host could give out (`reachableMegabytes`, 3482 MB) is below the minimum, and admits the build with what is free (`shrunk`, bilingual note `shrunk`).
2. **The Rust mirror never sent the floor.** The native `repo cargo` path sizes its request in Rust (`size_cargo`) and its wire document carried neither `minimumMegabytes` nor `floorMegabytes` for cargo. Without them the decision cannot relax: the request needed 5975 MB, only 3482 MB were providable, nothing else could ever be freed by us, and the request waited without end. (The TypeScript decision handles the same request correctly: a new vector test proves it admits it as `shrunk`.)
3. **No final refusal in Rust.** The TypeScript gate refuses a request whose least need exceeds everything the host can give out for `wait.unreachableMilliseconds` (`memoryUnreachable`, bilingual). The Rust gate had no such rule, so any non-shrinkable request above the providable ceiling (for example a fixed tool) waited for ever there too.
4. **Shrunk grants were printed and sized as normal ones.** The Rust gate collapsed the reason `shrunk` to `fits`, printed the generic admission line, and handed the compiler broker the nominal plan memory instead of what the shrunk grant holds.

## Fix (clean design, no legacy path)

- **Elastic work clamps.** `size_cargo` now takes the reduced start (`cargo::reduced_start(lineage)`, mirror of `cargoReducedStartMegabytesV1`) and, when the learned reservation exceeds it, carries `minimumMegabytes` (the learned reservation) and a new request field `floor` (wire `floorMegabytes`). `Request::minimum_booking` returns the floor. The decision admits with what is free (never more than free, never more than asked) once that covers the floor. The compiler units grow the grant on demand afterwards; for a `shrunk` grant `Grant::compiler_megabytes` is what the grant holds, not the nominal plan, so a unit the grant does not pay for asks for growth.
- **Bilingual note.** The Rust admission message now prints the catalogue line `shrunk` (en/de) with reserved, wanted, minimum; the reason `shrunk` is preserved through `pick`.
- **Non-elastic and truly unfittable requests are refused, never waited for.** The Rust gate mirrors the TypeScript rule: when the least need (floor or minimum, at least the policy minimum) exceeds `reachableMegabytes` for `wait.unreachableMilliseconds` (`Pending.unreachable_since`; memory that other programs give back restarts the count; quiet, growth and rebuild requests are exempt), `attempt` returns `Error::Refused` with the catalogue text `memoryUnreachable` in English and German, joined by ` / `. The `repo` runner prints that text instead of a debug dump.
- No migration, no compatibility layer: the fixture `cargo-tools.json` was corrected by hand to the new request wire.

## Files

- `📏️decision/🧭️run/policy.rs` (`floor` field, `size_cargo` parameter, wire, `minimum_booking`)
- `🦀️cargo-grant/🦀️.rs` (`reduced_start`)
- `🎫️gate/🚪️selection/🦀️.rs` (`unreachable_since`, refusal, `Grant` wanted/minimum, `shrunk` message and broker memory), `policy.rs` (`Choice::Unreachable`, `shrunk` reason, lane need), `notice.rs` (`Unreachable`, `unreachable_refusal`), `learning.rs` (reduced start passed)
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⌨️command/🏃️run/🦀️.rs` (refusal text printed)
- Tests and vectors: `🧪️tests/🚫️unfittable-request/` (`🟦️.ts`, `🐍️.py`, `🧫️fixtures/🔣️.json`), `🧪️tests/🦀️cargo-grant/🧫️fixtures/reduced-start.json`, `🧪️tests/🦀️cargo-grant/🐍️oracle/reduced-start.py`, `🧪️tests/🦀️cargo-grant/🟦️.ts`, `📏️decision/🧭️run/🧪️tests/🦀️.rs` and `cargo-tools.json`, `🎫️gate/🚪️selection/🧪️tests/unfittable.rs` and `🦀️.rs`

## Tests (shared vectors, language agnostic, independent oracle)

- `🚫️unfittable-request/🧫️fixtures/🔣️.json`: four cases by room above the floor (2912 MB: `shrunk` with 2912; 3724 MB: `shrunk` with 3724; no reduced start: waits; room below the reduced start: waits). The Python oracle (`🐍️.py --check`: consistent) models the rule independently; TypeScript (`decideHostCapacityV1`) and Rust (`policy::pick`) read the same vectors.
- `reduced-start.json` + `reduced-start.py` (oracle): minimum 5975 / floor 2112 for the learned `test` class, 3584 / 1664 for `check`, 3584 / 2112 for a typical class; checked by TypeScript `boundCargoRequestV1` and Rust `size_cargo`.
- Rust gate: `a_request_that_waits_for_memory_no_release_can_give_is_refused_once_waiting_cannot_help` runs `wait_owned` against a real ledger directory and asserts the refusal after the authored unreachable time, in both languages, and an empty queue afterwards.

## Results

- TypeScript (`repo test-file`): `🧪️tests/🚫️unfittable-request/🟦️.ts` 1 pass (oracle equals implementation on all four vectors; red first: before the vector used the pinned floor the first run showed the implementation reserving 4140 MB against the oracle's 2912 MB because the pinned test policy has a 2048 MB floor, so vectors now state the room above the floor); `🧪️tests/🦀️cargo-grant/🟦️.ts` 23 pass (includes the new `reduced-start.json` vector).
- Rust (`repo cargo --store=shared --configuration=prototype -- test`): `semio-framework-capacity-run-admission` 24 pass (new: `a_cargo_build_above_what_the_host_can_give_out_is_admitted_with_what_is_free`, `a_request_that_waits_for_memory_no_release_can_give_is_refused_once_waiting_cannot_help`; the refusal test first failed because the German/English template was read from the wrong catalogue branch, `errors`, and now passes); `semio-framework-capacity-run-request` 16 pass (new: `a_cargo_request_carries_the_reduced_start_it_can_shrink_to`; `fresh_cargo_requests_and_nominal_plans_match_the_public_gate` passes against the corrected `cargo-tools.json`).
- `semio-framework-capacity-ledger`: 40 pass, 1 fail: `receipt::tests::holder_lends_while_its_whole_tree_waits_and_resumes_when_a_process_runs_again` (`assert step(&policy) > before`, `📜️receipt/🧪️tests/🦀️.rs:468`). Not touched by this change (the ledger crate and that test were not edited by me; `📜️receipt/🦀️.rs` and `🎫️gate/🦀️.rs` carry other agents' uncommitted edits). It also fails when run alone and is a process-tree/lend timing test; treat as a separate open item. The learned-request receipt test (`learned_request_separates_the_paid_booking_from_the_declared_envelope`) with the new `floorMegabytes` wire passes.
- Promotion: `SEMIO_REPO_SEAL=promote repo fleet status` promoted sealed snapshot `ad35d3014a35` containing all of the above.
- **Install not done**: another agent's `repo run repo-mcp:install` (pids 86230/86231/86260, started before my promotion, running for over an hour while it compiles) holds the install; I did not start a second one and did not kill it. Its result may predate this change; once it ends, run `SEMIO_HOST_CAPACITY=off repo run repo-mcp:install` again so the installed `repo` binary (native cargo gate, `⌨️command/🏃️run/🦀️.rs` refusal text) carries the fix. Until then the installed binary still waits for ever on such a request; the fix is live in TypeScript and in the sealed sources.

## Not changed / open

- The reduced start is the same orchestrator-plus-one-unit floor the TypeScript path always used; a host that cannot even give that is refused after `wait.unreachableMilliseconds` (180 s), as in TypeScript, with the final bilingual text.
- Rust refusals for `never` and `starved` still print the bare reason; only `memoryUnreachable` was given its catalogue text.
