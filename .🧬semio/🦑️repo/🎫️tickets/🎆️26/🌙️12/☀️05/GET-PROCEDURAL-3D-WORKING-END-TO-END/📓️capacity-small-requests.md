# Capacity: small requests under a lane loan

## Live bug

A `repo test-file` gate request (512 MB) waited 2700 s (`🗑️generated/warden-reclaim/final.txt`), alternating "not enough free memory (984 MB spare)" and "an earlier request has priority ... behind cargo 081c02 (2594 MB)", once with 2893 MB spare.

## Root cause (both defects)

Grant `XSvteu` (command, 3000 MB) held a `lane-loan` (`admission.rule`, confirmed in `repo capacity status`): a heavy grant that borrowed the whole light lane. While a loan is in the ledger the old code did two things:

1. `hostLightLaneV1` booked the whole lane as taken, so no small request got a `light-lane` admit.
2. `lendHostLaneV1` then rewrote every small admit of the ordinary queue into `wait`/`queue-order` after the evaluation had run. Requests decided later in the same pass (the ones ahead of the printed one) had already spent memory on those rewritten admits.

Defect (b): a small request waited behind the heavy head (cargo 2594 MB) for the whole loan, i.e. the whole build (`queue-order` with 2893 MB spare, "behind the host itself" at the end).

Defect (a): the hidden term was the memory of admits that were dropped afterwards. The printout counts only the final decisions ("0 MB admitted ahead"), the decision of the later request had counted the phantom ones, so `memory` was reported with need 512 < spare 984. There was no lane term, no per-job multiplier and no cpu: the lane prints 0 under a loan (the borrower's grant already holds it), which is correct.

## Fix (TS and Rust twin)

New `evaluateUnderLoanV1` (TS, `📏️decision/🟦️.ts`) and `under_loan` (Rust, `📏️decision/🛤️light-lane/🦀️.rs`, called from `evaluate` in `📏️decision/🦀️.rs`):

- With a loan in the ledger the loan no longer reserves the lane against small requests. Small requests (least need <= `lightLane.maximumRequestMegabytes`, 1024 MB) are admitted in arrival order with reason `light-lane` while their need fits the real spare (the evaluation of the ledger without waiters: available - floor - charge - reserved-not-resident, or the managed budget when tighter) and pressure is not critical. They never queue behind a heavy head.
- When the spare is short they wait with reason `memory`, never `queue-order`; this is the bound: the loan cannot starve a small request that physically fits.
- The heavy waiters are then decided on the ledger plus the small admissions (as grants that already hold their need; the sample they see has it removed from available), and the reported `headroomMegabytes` is the one before those admissions. So `headroom - admitted ahead` is exactly the spare of each later waiter, and a `memory` wait always has spare < need (the printed arithmetic is the decision's arithmetic).
- Removed the loan branch of `lendHostLaneV1` / `lend_lane` (the post-pass rewrite). `hostLightLaneV1` still books the lane as taken under a loan, only for `hostSpareTermsV1` (prints lane 0).
- Native gate `🎫️gate/🚪️selection/policy.rs`: `pick` already accepts `light-lane` and `lane-loan` admits (fixed earlier, see `📓️capacity-growth-light-lane.md`); nothing more to change. The TS gate admits every admit verdict. `shared-writer`, blockers and the waiting line need no change.

## Tests (test first)

- `🧪️tests/🪶️small-request/🟦️.test.ts` + `🧫️fixtures/🔣️.json` (language-agnostic worlds with the two live ledgers: 984 MB spare; 2893 MB spare with three small requests behind a 2594 MB head; two of three fit; short spare; critical pressure), an independent SQL computation of the spare (6728 - 3276 - 1228 - (3000 - 1760) = 984), a waiting-line check (spare < need, no lane term), and a 4000-world seeded invariant (a `memory` wait always has headroom minus admitted ahead below its need, with and without loans, more than 200 loan worlds).
- `📏️decision/🧪️tests/native-cases.json`: two scenarios (small request beside a loan admitted ahead of a heavy head; waits for memory when short). They run in the SQL-oracle/native parity test and the native evaluator hook.
- `🎟️lane-loan` fixture: the "light request arriving while the loan is held" world now expects `admit light-lane`; new world with a short spare expects `wait memory`; world host overrides supported.

## Warden tests

`🧹️disk-watermark/🧪️tests/🟦️.ts`, `🎯️image-areas/🪜️escalation.test.ts`, `🎯️image-areas/🟦️.test.ts`: 49 pass after a fix. One failure: scenario "free space oscillating around the hard watermark ... an image reclaim runs on while the host cools down". The pure decision (`decideDiskWatermarkV1`) no longer escalates a running image reclaim after a futile host run (as intended and as the scenario name says), but the Python oracle and the authored trace still escalated. Fixed the independent oracle (`🐍️oracle/🐍️.py`, same rule) and regenerated that one trace in `🧫️fixtures/🔣️.json` (oracle and real controller agree: image reclaim 4000-34000 ms frees 4 GiB, then host hard reclaims).

## Results

- Run with the repo's bun runtime directly, because `repo test-file` itself sat in the capacity queue (this bug; the native binary is stale): 115 host-capacity test files (`🧪️tests`, `📏️decision/🧪️tests`, `🎫️gate/🧪️tests`): 629 pass, 7 skip, 0 fail. `⛓️hold-and-wait/🚪️gate` passes with `--timeout 90000` (its 5 s default is exceeded on this loaded host; unrelated).
- The Rust change (`under_loan`, `evaluate` wiring, removed loan branch) is NOT compiled (no builds allowed). It is small and mirrors the TS line by line, but unverified; `repo cargo ... test -p semio-framework-capacity-decision` is the next check. No Rust test was added: the shared vectors only reach the decision crate through the neutral policy, and including the product policy from the crate would break its source boundary.

## Rollout

`repo run repo-mcp:install` IS required: the native binary hosts the native gate and the Rust decision, so until it is rebuilt a native waiter keeps the old behaviour (and the earlier `light-lane` admit fix of `📓️capacity-growth-light-lane.md` is also pending). TS callers (`repo capacity status`, TS gate) pick the fix up after the sealed snapshot is promoted (`SEMIO_REPO_SEAL=promote`).
