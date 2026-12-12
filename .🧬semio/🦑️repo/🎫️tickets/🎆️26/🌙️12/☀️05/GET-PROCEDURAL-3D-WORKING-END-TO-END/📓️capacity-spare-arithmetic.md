# Capacity spare arithmetic

## Root cause

The missing 3276 MB is not the floor twice. It is two named, legitimate deductions that the printouts never showed. They sum to 3276 MB by coincidence on a 16384 MB host (floor = floor(20% of 16384) = 3276):

| term | MB | where | policy |
| --- | --- | --- | --- |
| light lane | 2048 | `hostLightLaneV1`, applied in `evaluateHostCapacityV1` before `decideHostCapacityV1`: `available - (room - held)` | `hostCapacity.lightLane.megabytes` (2048, requests up to 1024 MB) |
| pressure charge | 1228 | `admissionHostV1`, capped at `maximumBasisPoints` (750 bp of 16384 = 1228) | `hostCapacity.memory.pressureCharge` |

Spare = 9639 - 3276 floor - 2048 lane - 1228 charge - 0 held = 3087, exactly the `repo capacity status` value. The same applies to the waiting line (8295 - 3276 - 2048 - 1228 = 1743). The pieces the task suspected are not involved: the interactive reserve (4096 MB, 25%) and `unmanaged` only shrink `share`, which feeds the budget limit and never `observed`. The binding limit was `available`, not the budget.

The printouts used the raw sampled `available` while the decision used the lane- and charge-reduced host.

## Double count?

No. Floor, lane and charge are three distinct quantities, so the decision is unchanged. A 16384 MB host with 9639 MB available and no grants of ours has 4315 MB spare (9639 - 3276 - 2048 lane; 6363 MB without a lane) and 3087 MB when the pressure charge takes its 1228 MB.

Is it harmful? The lane is kept free for requests up to 1024 MB even when none waits, so a lone heavy unit never sees it. That is intended policy, but it is what holds the 4217 MB brep unit back.

## Knob for a lone 4.2 GB unit on a 16 GB host

`hostCapacity.lightLane.megabytes` in `policy.json` (a sibling of `memory`, not inside it). The unit needs 4217 MB. With the charge at its cap, spare = 9639 - 3276 - 1228 - lane >= 4217 needs lane <= 918 MB. Setting it to 0 gives 5135 MB; 512 gives 4623 MB. The secondary knob is `memory.pressureCharge.maximumBasisPoints` (750). Lowering it alone is not enough: with the 2048 MB lane kept, even a charge of 0 gives only 4315 MB, which fits 4217 MB only by 98 MB.

The policy value is unchanged; the decision was fixed instead (next section).

## Changes

- `🌡️host-capacity/📏️decision/🟦️.ts`: new `hostSpareTermsV1` returning `{laneMegabytes, chargeMegabytes}`, plus the new message names in the `formatHostCapacityV1` union.
- `🌡️host-capacity/🎫️gate/🟦️.ts` (`hostWaitingLineV1`): prints the lane and charge terms, and the budget remainder now accounts for them.
- `🛍️products/🦑️repo/.../🌡️host-capacity/⌨️command/🟦️.ts`: `repo capacity status` prints the full equation and names the binding limit.
- `🌡️host-capacity/🧬️schema/🔣️.json`: `waitingLane`, `waitingCharge`, `statusLimitAvailable` and `statusLimitBudget` in en and de, and the `waiting` and `status` texts.
- `🌡️host-capacity/🧪️tests/🟦️.ts`: placeholder values for the messages test.
- New `🌡️host-capacity/🧪️tests/💸️spare-arithmetic/🟦️.test.ts`: the real policy, an independent SQLite computation as oracle, the three scenarios above, and the en and de waiting lines.

Lane and charge are printed only when above 0, so lines for hosts without them are unchanged.

## Tests (`repo test-file`)

- `💸️spare-arithmetic/🟦️.test.ts`: 3 pass
- `🧪️tests/🟦️.ts`: 31 pass
- `🧾️blockers/🥒️.feature`: 4 pass (runs `🧾️blockers/🟦️.ts`)

Not done: the Rust mirror was not touched, since the evaluation shape is unchanged. A Rust port of `hostSpareTermsV1` is open.

## Lane loan (decision fix)

Rule (TS `lendHostLaneV1` in `evaluateHostCapacityV1`, Rust `lend_lane` in `📏️decision/🛤️light-lane/🦀️.rs`, called from `evaluate`): when no small request waits and no small grant runs in the lane, the first waiter with reason `memory` borrows the whole lane if the evaluation with the lane given back admits it. It qualifies at once when nothing of ours runs, else after `wait.headOfLineMilliseconds`. The decision carries reason `lane-loan` and trace rule `lane-loan`, which the gate writes into the grant's `admission`. While such a grant is in the ledger, `hostLightLaneV1` (`light_lane` in Rust) books the whole lane as taken, so small requests wait with reason `queue-order` until the borrower ends. The pressure charge is untouched. Other requests keep the decision they had without the lane, and any request the extra memory would newly admit waits, so there is only one borrower.

"Releases" (the borrower giving the lane back before it ends) is not implemented: the loan lasts until the grant ends.

Schema: `lane-loan` added to the reason enum and the Admission and decision-trace rule enums, with en and de reason texts. The runtime schema subset was regenerated.

Tests:
- `🧪️tests/🎟️lane-loan/🟦️.test.ts` with the language-agnostic fixture `🎟️lane-loan/🧫️fixtures/🔣️.json`, on the real policy, a 16384 MB host, 9639 MB available and the full 1228 MB charge:
  - a lone 4217 MB request is admitted (`lane-loan`);
  - the same request with a light request waiting is not admitted;
  - a light request arriving while the loan is held waits (`queue-order`);
  - a busy host with a head that is not yet patient keeps the lane.
- The shared `🛤️light-lane` vectors (TS, Rust and the Python oracle) now say that a lone heavy request borrows the lane, and gain a case that a heavy request cannot take the lane while a small one waits.
- `💸️spare-arithmetic` uses a 5200 MB request, which cannot fit even with the lane (5135 MB), so its waiting line still appears.

Results:
- Full host-capacity and gate run (117 files): 112 pass, 5 fail. Fixed since: the runtime schema subset, after regenerating it.
- Unrelated, as far as I can tell:
  - `📏️decision/🧪️tests/🟦️.ts` (session cap): wait:memory where admit was expected. The loan code never changes a result unless it admits the head, so this is not from the loan.
  - `💿️leaked-images`: a 30 s timeout.
  - `🌤️followup` and `🧭️liveness` features: errors on this memory-starved host; the liveness run was cancelled while it waited for capacity.
- The Rust mirror is not compiled or run; no builds were allowed, so it is unverified. It shares the TS vectors (`🛤️light-lane/🦀️.rs`), which will exercise it on the next cargo test.

## Promotion and status

Promoted with `SEMIO_REPO_SEAL=promote repo capacity status` (sealed snapshot ffd28469c88e). Both lines (the waiting line, and the status line from TS) read from the TS decision, so they follow the loan.

Problem: the native `repo capacity status` binary was built earlier with an embedded copy of the schema from my first edit. Its status line prints the raw placeholders `{lane}{charge}{held}{budget}{limit}`. In the source the `status` text is back to the original, and the new equation is a separate `statusSpare` line that the Rust code (`📋️status/🦀️.rs`, `spare_terms` in the decision crate) now prints as a second line. Until the native repo binary is rebuilt, the status line is ugly but the decision is correct. I did not rebuild it (no builds).

## Verification round (Rust mirror, failing suites, native status)

### Rust mirror
`repo cargo --store=shared --configuration=prototype -- test --manifest-path 📏️decision/📦️packages/🦀️rust/Cargo.toml -p semio-framework-capacity-decision --no-fail-fast`: compiled without change, all 7 test binaries pass, including `light_lane::tests::shared_light_lane_cases` and `🛤️light-lane/🦀️.rs` on the shared vectors (lane-loan cases are in `🛤️light-lane/🧫️fixtures/🔣️.json`). TS and Rust agree.

### Session-cap test (`📏️decision/🧪️tests/🟦️.ts`)
Probe (scratch, removed): spare of the scenario is 7800 - 3276 floor = 4524 MB; the light lane (2048 MB) leaves 2476 MB, 24 MB short of the 2500 MB request. Variants: lane 0 -> admit, pressure charge 0 -> still wait. The lane loan is inert here (not alone, and `wait.headOfLineMilliseconds` = 30 min is not reached), so the loan did not cause it; the lane predates it. Real cause: the fixture was written without a lane and this test is about the session cap. Fix: the test policy sets `lightLane.megabytes` to 0. Passes.

### Other failures (all real, none host flakiness)
- `🧭️liveness`: the test extracts `withHostCapacityV1` and injects its ports; the gate now calls `requesterOfV1`, which was not injected (ReferenceError, fallback never reached). Fix: import and inject `requesterOfV1` in both port sets in `🧭️liveness/🟦️.ts`.
- `🌤️followup`: `🐍️oracle --check` said STALE; the oracle (independent) disagreed with the stored vectors for about 20 decisions (e.g. followup-11 `queue-order` vs `memory`). TS matched the regenerated vectors in all 220 worlds, so the stored fixture was stale. Fix: regenerated `🧫️fixtures/🔣️.json` with the oracle; `--check` now reports equal.
- `💿️leaked-images` 30 s timeout: deterministic hang. The uncommitted test edit made the injected clock advance only inside `sample`, while `currentSample` reuses a cached sample when age <= `sampleMaximumAgeMilliseconds` (0): frozen `now` meant age 0, so the sample was cached forever. The inclusive bound is intended (the Rust mirror uses the same). Fix in the test: `now:()=>++clock`. Passes in 1.5 s.

### Native binary and status
The installed binary had the new schema text but old code (raw `{lane}{charge}...`). Rebuilt with `repo run repo-mcp:install` (`SEMIO_REPO_SEAL=promote repo run repo-mcp:install` only promotes the TS snapshot and builds nothing). The rust image was full (32 MiB free) at first, so the first cargo attempt failed with ENOSPC; it freed up by itself and the build ran. Second bug found in `⌨️command/📋️status/🦀️.rs`: `spare` was stored as float and read back with `as_u64` (0), so lane and charge vanished; now stored as integers, and `held`/`spare` read with `as_f64` (negative spare survives). Result:

`spare 299 MB = 6669 MB available - 3276 MB floor - 1040 MB kept free for small requests (light lane) - 1228 MB charged for compressed and swapped memory (pressure charge) - 826 MB reserved but not yet resident; limit: the free memory`

6669 - 3276 - 1040 - 1228 - 826 = 299, so it adds up.

### All host-capacity tests
`repo test-file` on all 173 files under host-capacity (tests, `.test.ts`, features): 164 passed, 0 failed, 0 skipped, 0 not run (291 s).
