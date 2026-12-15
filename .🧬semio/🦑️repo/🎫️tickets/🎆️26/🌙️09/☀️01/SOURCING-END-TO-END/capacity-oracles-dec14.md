# Capacity oracles after the 2026-12-14 decision changes

Root: `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity` (`$H`). Tests: `$H/🧪️tests`.
Rule changes read: persistent grants do not block the loan, the `reserved` barrier is gone (a request no host state can serve is never head, installs no barrier, blocks nobody), the loan hold is bounded, elastic largest fit.
Drained reach used below: `min(available + our grants - floor, budget share)`.

## Decision per file

| File | Verdict | Cause |
| --- | --- | --- |
| `🚦️starvation/🟦️.ts` | old rule | The foreign-dip scenario had foreign memory (6500 MB) that left less than the 7680 MB request even after every run of ours ended; the old `reserved` barrier held the stream for it. Such a request now holds nothing. |
| `🚦️starvation/🪨️unachievable-head` | old rule | Batch stream was expected to be held behind the unachievable head (reserve, then line). Now no priority is held. |
| `🚧️growth-barrier` | old rule | Run 11: growth 5491 MB fits the reach (5836) but not the drained room (5395): it used to set the barrier. Now it blocks nothing. |
| `🛠️install-priority` | old rule | An install request of 8000 MB with drained room 7904 MB can never fit: it no longer heads the line, so an ordinary request that fits starts. |
| `🛤️light-lane` | old rule (earlier lane loan, not today's four) | "Heavy requests cannot consume the lane" ran on an idle host (no grants): the idle lane is lent to the head (`lane-loan`, intended since 2026-12-13). The invariant is kept with a running small grant. |
| `🪂️easy-backfill` | old rule | "The releases never make the head fit": head 14000 MB beyond what the host can ever give kept the strict reservation. Now it is no head. |
| `🎟️lane-loan/🌱️growth.test.ts` | real regression in code | The growth of the only grant must borrow the idle lane; `lendHostLaneV1` counted the growth's own parent as a running non-persistent grant (`alone` false, small-grant check). |
| `🦀️cargo-grant/selection-quote.test.ts` | real regression in code | `createToolAdmissionV1` (`🧰️tools/🏃️run/🟦️.ts`) quoted a cargo ask at the closure hint only; the measured class peak (`cargoSelectionPeakHintV1` of `measuredHostPeakV1`) was wired only in the product gate. Quote was 8123 MB instead of 1250 MB. |

## Changes

Code (twin kept):
- `📏️decision/🟦️.ts` `lendHostLaneV1`: the grant a growth request extends (`hostGrowthOfV1`) no longer counts for the small-grant check and `alone`; the small-grant check moved after the head is found (same early returns).
- `📏️decision/🛤️light-lane/🦀️.rs` `lend_lane`: same change (parent via label `unit-growth:`).
- `🧰️framework/🔨️modules/🏃️process/🧰️tools/🏃️run/🟦️.ts`: cargo ask is bounded by `cargoSelectionPeakHintV1(closure hint, measuredHostPeakV1(...))`, one store read.

Oracles, fixtures, worlds:
- `🚦️starvation/🐍️.py`, `🧫️fixtures/🔣️.json`: `reserved` removed; `foreign.highMegabytes` 6500 -> 4500 so the request drains (the barrier of a servable request is still proven: admitted at 120 s, never without the reservation).
- `🚦️starvation/🪨️unachievable-head/🐍️.py`, `🟦️.ts`: no pre-aging hold or reserve; batch count equals interactive count (the `🟦️.ts` assertion `less than` became `equal`).
- `🚧️growth-barrier/🐍️oracle.py`, `📋️cases.json`, : a growth holds work back only if it drains; run 11 case expects `small admit`; the strict-reservation case uses growth 5300 MB (drains).
- `🛠️install-priority/🐍️.py`, `🧫️fixtures/🔣️.json`: head must be reachable (install also within the budget); case renamed, expects `ordinary`.
- `🛤️light-lane/🧫️fixtures/🔣️.json`: old case now has a 200 MB running grant (heavyView 4652, nothing admitted); new case "idle host lends the lane" (heavyView 4452, admitted `heavy-b`). Shared with Rust test.
- `🪂️easy-backfill/🐍️.py`, `🟦️.ts`, `🧫️fixtures/🔣️.json`: oracle reports `unreachable` per case; unreachable head leaves nothing reserved; two TS tests skip those rows; case renamed.
- `🎟️lane-loan/🦀️.rs`: Rust twin test for `🧫️fixtures/growth.json`; `🌱️growth.test.ts` doc link fixed.

## Results

`repo tools exec --light bun -- test <file>`, one file at a time, all 145 TS test files under `$H/🧪️tests`, `$H/📏️decision`, `$H/🎫️gate`, `🧰️tools/🏃️run`: 824 pass, 0 fail (before: the eight above failed). The eight: starvation 9, unachievable-head 3, growth-barrier 2, install-priority 5, light-lane 3, easy-backfill 5, growth.test 1, selection-quote 2.

## Open
- Rust not built (no cargo while the launch runs): `lend_lane` change, the new `lane-loan` growth test and the changed shared fixtures (`install-priority`, `light-lane`) are checked by inspection only.
- Consequence of the rule worth knowing: reachability is judged on the current sample. A request that is reachable only at moments (foreign memory flapping above and below its need) holds no line while unreachable; it is served only when the stream leaves room at a reachable moment. The old foreign-dip scenario (6500 MB high) would now starve until the refusal rules (`hostRequestUnreachableV1`) act; I moved the fixture to a servable request instead of adding a smoothing rule.
- Running `repo` binary still holds the old decision until rebuilt.
