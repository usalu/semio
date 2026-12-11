# Capacity Admission Fairness and the Wait Line That Did Not Add Up

Observed on 2026-12-09, 22:40 to 23:50. Code: `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/`.

## Root causes

### 1. Starvation of `repo capacity run --memory=3072`

The shipped policy let a waiter form the head of the line only after `wait.headOfLineMilliseconds` = 1,800,000 ms (30 min). `agingMilliseconds` is 300,000 ms. For a non-far head the strict reservation also ends at `starvedMilliseconds` = 1,800,000 ms, so it ended the moment the line formed. Three holes remained:

- **Unprotected window.** From 5 min (aging) to 30 min the head was protected by nothing; the barrier only holds while `waited < aging`.
- **Growth bypass.** A request labelled `unit-growth:<grant>` (the `cargo-growth` grants of 228 to 1,028 MB) never saw the line: the line clause had `!isGrowth(waiter)`, and growth requests are also sorted first. Every one of them took room that the head needed, however long the head waited. The Rust queue (`📏️decision/🎫️queue/🦀️.rs`) mirrored it with `!waiter.growth`.
- **Unadmitted runs.** The `unadmitted-run` grants are warden observations of work that never asked the gate. They are not queue requests, so no admission rule can hold them. That is a leak elsewhere (the warden registers them), not a fairness rule. Likewise the run that grew from 733 MB to 2.5 GB observed grew in memory, not through a request.

### 2. The wait line that did not add up (5,453 shown, 2,655 spare)

The line prints the raw sampled `availableMegabytes` (8,729). The decision works on a different view of the host, with two deductions that the line never printed:

- **Light lane** (`lightLane.megabytes` = 2,048): `hostLightLaneV1` withholds the unused part of the lane from every heavy request, whether or not a small request asks. This is the 2,048 MB term.
- **Pressure charge** (`memory.pressureCharge`, capped at 750 basis points = 1,228 MB of a 16 GB host): `admissionHostV1` takes back compressed and swapped pages. 2,048 + 750 = 2,798, which is the observed gap of about 2.8 GB.

The `{budget}` term was derived as `available - floor - held - headroom` only when `binding === "budget"`, and it ignored both deductions. With binding `available` it stayed empty.

Are both deductions correct? Yes. They are the documented contracts of `🛤️light-lane` and `💳️pressure-charge`, and the decision uses them consistently (the drained room and the head's fit check use the same view). The defect was only that they were hidden. I kept the decision and show the terms. A consequence worth knowing: on a 16 GB host a heavy request sees at most 16384 - 3276 - 2048 = 11,060 MB, and under memory pressure less.

## Changes

Fairness:
- `📏️decision/🟦️.ts`: a growth request whose parent grant was admitted after the aged head arrived (a newcomer) is now held behind the head like any newcomer. It runs only when it fits beside the head's need now, or after the strict reservation, by the existing beside-the-head-at-drain rule. A growth of a grant that ran before the head arrived is not held: the head waits for that grant to end anyway, and holding its growth would only prolong the wait and risk hold-and-wait. The deadlock resolver (`deadlockMilliseconds`) stays as the backstop.
- `📏️decision/🎫️queue/🦀️.rs`: same rule mirrored (`owner` parent admitted at or after `line.arrived`).
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json`: `wait.headOfLineMilliseconds` 1,800,000 to 300,000, so the head forms at the aging bound and no wait is unprotected. The bound stays a policy value in the schema (`wait.headOfLineMilliseconds`), never a literal in code.
- `🧪️tests/🚦️starvation/🧫️fixtures/🔣️.json`: `headOfLineSeconds` 1800 to 300 (the Python oracle and the Rust test read it).

Wait line:
- Schema `🧬️schema/🔣️.json`: `waiting` gets `{lane}` and `{charge}` after `{available}` in English and German; new messages `waitingLane` and `waitingCharge` (en, de); `Evaluation` gets optional `laneMegabytes` and `chargedMegabytes` (emitted only when positive, so existing fixtures are unchanged).
- `📏️decision/🟦️.ts`: the evaluation reports both. `🎫️gate/🟦️.ts`: new `hostWaitTermsV1` prints lane, charge and the remainder as the budget term, so the equation sums by construction. `🎫️gate/🚪️selection/notice.rs` and `📏️decision/🦀️.rs` (`laneMegabytes`) mirror it in Rust.

Printed line after the fix, same shape as the incident:
`2177 MB spare = 8729 MB available - 2048 MB kept free in the light lane for small requests - 1228 MB charged for compressed and swapped memory - 3276 MB floor - 0 MB reserved but not yet resident - 0 MB admitted ahead` (8729 - 2048 - 1228 - 3276 = 2177).

## Tests (TypeScript only; no cargo or rustc was started)

New, written first and seen red before the code change:
- `🧪️tests/⚖️fair-admission/🟦️.ts`: shipped bound `headOfLineMilliseconds <= agingMilliseconds` (red: 1,800,000 > 300,000); no smaller run and no newcomer growth admitted ahead of an aged head for waits from aging to the starvation bound (red: both growths were admitted at 301 s); a newcomer that fits beside the head still runs; growth of a pre-head grant still runs; the head is admitted when the room carries it. 5 pass after the change.
- `🧪️tests/⚖️fair-admission/🧾️wait-equation/🟦️.ts`: the printed equation sums in en and de for six worlds (incident with lane and charge, lane only, charge only, budget binding, reserved but not resident, nothing held back), verified with an SQLite oracle, plus the incident terms are present. 7 pass.

Regression: all 124 test files of host-capacity under `🧪️tests` (`repo tools exec --light bun -- test <files>`): 767 pass, 4 fail.
- 3 fail identically without my changes (checked with the policy and the decision edit reverted): `📏️decision/🧪️tests` session-cap test, `⛓️hold-and-wait/🚪️gate` preemption, `💿️leaked-images` sweep timing.
- 1 flaky under load, passes alone twice: `🪆️nested-lease` "a busy parent whose resident memory...".
- `🚦️starvation`, `🪑️head-yield`, `🚧️head-of-line`, `🧷️shipped-policy`, `🧾️blockers`, `🏞️broker-spare`, `📉️elastic-curve` pass.

## Not verified

- The Rust edits (`🎫️queue/🦀️.rs`, `📏️decision/🦀️.rs`, `🚪️selection/notice.rs`) were not compiled, by the compiler-budget constraint. They need `cargo test` of the decision and gate crates once the Hub release build is done, in particular any Rust test that compares a whole evaluation JSON.
- The 37-minute stall also had `unadmitted-run` grants (warden observations); that leak is not addressed here.

## Promotion

A sealed promotion is needed. The commands run the sealed snapshot (the repo tool printed that the live tree has unpromoted changes under `🎫️gate/🟦️.ts`), and the policy file, the schema and the Rust crates only reach `repo capacity` after promotion and a rebuild. Not promoted by me.
