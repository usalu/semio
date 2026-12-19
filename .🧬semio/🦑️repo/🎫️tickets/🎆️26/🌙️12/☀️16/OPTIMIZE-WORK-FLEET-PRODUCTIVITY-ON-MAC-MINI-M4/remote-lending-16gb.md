# Remote Lending on 16 GB Workers

## Root cause

`evaluateRemoteExecutionAdmissionV1` asks the host decision (`evaluateHostCapacityV1`) for one request of the `lent` class. The decision withholds the light lane (`lightLane`: 2048 MB scaled by 625 bp = 1024 MB on 16 GB) from every request that is not small and local, `lent` included (`hostLightSmallV1` excludes `lent`; `lendHostLaneV1` only lends the idle lane to a non-lent head of the line). So on a 16 GB worker the spare is `available - 3276 floor - 1024 lane`, and a 2048 MB action needs `available >= 6348`. The lane loan does not help the remote candidate: it is a fresh waiter on every call (`arrivedAtMs = nowMs`), excluded from the loan by class, and a loan would park small local requests behind a remote action that cannot be preempted.

Further findings:

- A remote grant that holds at most `maximumRequestMegabytes` (the load report charges `held` units by what they hold now, often under 1024 MB) counted as a small local grant: it filled the lane and kept it withheld.
- 16 GB numbers: floor 20 % = 3276 MB (clamp 1536..4096), interactive reserve 25 % = 4096 MB (budget ceiling 9012 MB), lane 1024 MB, `kinds.build.megabytes` = 2048 MB, `smallestMegabytes` 256 MB. They are consistent; at most 4 units fit the budget, and a worker with 6000 MB free lends 1 unit at a time per 2048 MB above the floor. Left unchanged.

## Design

The lane exists so that small local requests never wait behind big ones. Lent work is not a local request and is never preempted, so the lane must neither be loaned to it as a parking loan nor be withheld from it while nobody uses it.

- `lendHostLaneToLentV1` (TS) / `lend_lane_to_lent` (Rust): when a `lent` request waits and the lane is idle (no small request waits, no small own grant runs, no `lane-loan` borrower), the lent request is decided, and the spare is reported, against the host with the lane given back. No `lane-loan` marker is written, so a small request that arrives later is admitted by the lane at once and parks nobody. The price is bounded: it may dip into the floor by at most the lane (1024 MB); the pressure gate then refuses every further lent admission. Local requests keep their decision.
- `hostLaneGrantV1` / `lane_grant`: a grant of the class `lent` never occupies the lane; the remote grants of the admission carry `priority: "lent"`.
- `hostLaneBorrowerV1` ignores resident `interactive-service` loans, as the Rust twin and the Python oracle already did.
- The reported `freeMegabytes` (scheduler placement) is the same spare, so placement and admission agree.

## Vectors

`🧪️tests/🎟️lane-loan/🧫️fixtures/🔣️.json` gained 10 cases with a 16 GB `topology` (floor 3276, lane 1024, action 2048): idle lane (6000 admits, 5000 waits), no declared lane (control), small waiter, small grant in the lane, running borrower, two lent actions, a running remote grant. The Python oracle (`🐍️.py`) computes `lentAdmits` independently; TS (`🟦️.ts`) and Rust (`🦀️.rs`) assert equality.

## Unrelated failures seen (not caused by this change)

- `🎟️lane-loan/🟦️.test.ts` expects a `worlds` fixture that does not exist.
- `🪶️small-request` (live ledger 1), `💸️spare-arithmetic` (lane 2048 expected, 1024 scaled; waiter now lane-loaned when alone), grant-format fingerprint, `unitBeyondHostV1` test in unit-admission, Rust `lane-scale` (twin differs from TS at the exact-fit edge).

## Twin alignment of the host-capacity decision (TS / Rust / oracles)

- Root cause of `lane-scale`: the shipped policy declares `lightLane.scaleBasisPoints: 625` and TS `hostLightLaneMegabytesV1` scales the lane (1024 MB at 16 GB), but the Rust `light_lane` read only `lightLane.megabytes` (2048). Rust withheld 2048 MB where the Python oracle and TS withhold 1024 MB, so at the exact-fit edge Rust waited. Fixed in `📏️decision/🛤️light-lane/🦀️.rs`: lane = `min(megabytes, floor(total * scaleBasisPoints / 10000))`.
- `🔓️loan-hold/🦀️.rs` now pins the full 2048 MB lane like its TS twin (`fullLaneHostPolicyV1`-style), since its vectors were authored with the unscaled lane.
- `🎟️lane-loan/🟦️.test.ts` was a stale copy of the `worlds` test of `🪶️small-request` (its fixture only has `cases`); rewritten self-contained (idle lane lent to an unqueued 5800 MB head: `lane-loan`, trace rule `room`, spare 9639 - 3276 - 1228 = 5135).
- `💸️spare-arithmetic` updated to the scaled lane (1024 MB, spare 5339/4111), the request of 6500 MB (a request up to 6363 MB is lent the lane), the current wait-line wording and the `status` message (`statusSpare` no longer exists).
- `🪟️lane-scale/zz.test.ts` (scratch probe and a copy of the contract without the running grant) deleted.
- Open: `🪶️small-request` worlds predate the loan parking (`hostLoanParkedV1`, `🔓️loan-hold`): small requests of other processes now wait `queue-order` behind a borrower, and own-process follow-ups under a loan are admitted without debiting the lane admissions from the heavy head (world 2 admits the 2594 MB cargo head on 2893 MB spare beside three 512 MB lane admissions). Same result at HEAD; needs a decision, not a test tweak.

## Loan parking decided, grant format 10, test triage (2026-12-19)

### Decision implemented: small requests under a lane loan
- Other processes: wait `queue-order` while a `lane-loan` borrower runs (`hostLoanParkedV1` / `parked`, unchanged).
- The borrower's own process: admitted by the lane only while the part of the borrower's reservation it does not hold yet (`reservedMegabytes - observedMegabytes`), less what its own lane grants already took, covers the request (`covered` in `hostLightLaneV1` / `light_lane`), together with the existing lane room. Beyond that it is no lane request: it is decided by memory like any other (`memory` / `queue-order` behind the head). No fresh host memory is lent on top of the loan, so the lane is never double counted (the unrealized remainder is already excluded from the spare the heavy head sees: world 2 admits the 2594 MB cargo on 2893 MB spare beside two 512 MB own requests paid by the 1240 MB remainder).
- Twins: `📏️decision/🟦️.ts`, `📏️decision/🛤️light-lane/🦀️.rs`, oracle `🧪️tests/🔓️loan-hold/🐍️.py` (`cover`, `paid`). Vectors: `🔓️loan-hold/🧫️fixtures/🔣️.json` +4 cases (own follow-ups beyond the cover, 16 GB topology floor 3276 / lane 1024 via `scaled`, nearly resident borrower, 16 GB without the loan); the TS and Rust harnesses read the optional case fields `availableMegabytes`, `borrower`, `scaled`.
- `🪶️small-request` worlds rewritten (premise predated parking): 9 worlds, other-process worlds expect `queue-order`, own-process worlds expect `light-lane` up to the cover, then `memory`/`queue-order`; the waiting-line test reads world 8.

### Triage of the failing `🟦️.ts` files
Fixed (cause, change):
- `🪤️foreign-row` fingerprint: the `Request`/`Grant` priority enum gained `tooling`. `Protocol.grantFormat` 9 -> 10 (`🧬️schema/🔣️.json`), fixture `current` 10, fingerprint of 10 recorded, rows 10/9 shifted to 11/10, `🛑️outdated.test.ts` 11/10. `🗜️runtime/🔣️.json` regenerated (`bun 🧬️schema/🗜️runtime/🟦️.ts`). Rows of format 9 stay readable through `liftPreviousFormatGrantV1`.
- `🧗️ladder/🚪️gate` format assertion: now the protocol's `grantFormat`, not literal 9.
- `🧗️ladder/🚪️gate` speculative pause: the gate ignored `options.guard` (declared in `📋️contract`, used by the test since 775), so the injected sender never saw SIGSTOP/SIGCONT; `signalTree` now passes `options.guard?.send` to `sendRecordedSignalV1`.
- `🦀️cargo-grant` Windows entry: `cargo.cmd` quotes `"--store=..."` and `"--configuration=..."` (06:21 on 12-16); the test expected the unquoted text. Expectation and token expansion (quote stripping like argv parsing) updated.
- `📐️scaling` cold sizes: the oracle and fixture treat an envelope target (end-to-end profile) as a mandatory plan (unclamped fixed block and worker, `mandatoryPlan: true`, minimum = whole) while `sizeHostRequestV1` clamped it to the share. `sizeHostRequestV1` now emits it (schema already had `mandatoryPlan`).
- `🏠️hermetic-ledger`, MOUNTED rustc suspension, undersized parent, 300 s `🧾️grant-record` timeouts of the earlier list: the first two pass when bun runs from the repo root (the root `bunfig.toml` preloads the scratch and orphan guards; started inside the folder they do not load); see below for the third.

Not mine (in-flight work of others, evidence):
- `⏲️service-held` (`hostServiceBlockedV1`), `💰️funded-plan` (`fundedHostPlanV1`, `mandatoryShrinkTargetV1`, TS side of `mandatoryMegabytes`), `🚀️offloadable` (`cargoOffloadAllowedV1`), `🛡️warden/🧪️tests/🛡️grant-covers-life` (`wardenAdoptionDispositionV1`): the tests were committed in 775/776/777 and the exported function exists nowhere (not in HEAD, not in the worktree), so the implementation is still outstanding.
- `🧾️grant-record` "a request the host can never give": `🎫️gate/🟦️.ts` (staged and unstaged edits by someone else) now reshapes a request down to the reach (`reshapes`, `🧶️reshape`) and waits instead of refusing; with 4000 MB available under a 4096 MB floor it waits for memory until the unreachable bound (5 min), so the typed refusal the test awaits does not come. The test needs the reshape owner's decision (assert the reshape, or a host below the hard minimum for the refusal).

### Results
bun from the repo root, every `🟦️.ts` / `🟦️.test.ts` under `🧪️tests` (161 files): 157 pass; the 4 failing are the not-mine items above. The warden `🧪️tests` subtree: all pass but `🛡️grant-covers-life`. Rust (`capacity-decision`, `host-capacity-tests`, `ledger`, `run-admission`, `schema`, `lanes`): 161 passed, 0 failed.

### Update: `🧾️grant-record` after the coordinator's decision (gate reshape kept)
The never-fits test now uses a host below the hard minimum (3000 MB total, typed refusal, 20 s bound). New test: a 20000 MB graph plan on an 8192 MB host with 4000 MB available is reshaped to the shape limit (`need 4096 MB`, never 20000), waits with reason `not enough free memory`, reports `past the wait limit of 1s` once the batch deadline (set to 1000 ms in the test) passes, is never admitted, and ends promptly on abort leaving no grant row (30 s bound). The progress/bound mechanism is the existing wait notice (`hostWaitNoticeV1`): a changed state (here pastDeadline) is written in full, otherwise the repeat is throttled; the gate was not changed. File passes 8/8 from the repo root.
