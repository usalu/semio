# Post-Release Carve Runbook (2026-12-04)

The queue that runs once the coordinator lifts the process hold. Run the steps one at a time, never in parallel with a release compile. Details are in the linked notes.

| # | Work | Stage | Note |
|---|------|-------|------|
| 0 | Consumption-test runtime oracle (follow-up to the landed lean-by-default change, rollback point `w-20261205T053033-2def4c`) | `🗑️generated/c` (rebuild: `consumption-oracle-stage.py`) | [regular-wasi-lean-2026-12-04.md](regular-wasi-lean-2026-12-04.md) |
| 1 | Overlay machine-state fix (`SEMIO_MACHINE_STATE_DIRECTORY` → live `.cache`) plus the end-to-end ingress test | `🗑️generated/f` | [staged-lock-regeneration-2026-12-04.md](staged-lock-regeneration-2026-12-04.md) |
| 2 | TXT split (contract, editor, runtime) | `🗑️generated/s` (rebuild: `stdio-txt-carve-stage.py`) | [stdio-txt-carve-2026-12-04.md](stdio-txt-carve-2026-12-04.md), [txt-carve-desk-check-2026-12-04.md](txt-carve-desk-check-2026-12-04.md) |
| 3 | Member store-open erased core | `🗑️generated/m` (rebuild: `stdio-member-carve-stage.py`) | [stdio-member-carve-2026-12-04.md](stdio-member-carve-2026-12-04.md), [member-carve-desk-check-2026-12-04.md](member-carve-desk-check-2026-12-04.md) |
| 4 | Energy model-initialization split into three leaves | `🗑️generated/e` (build: `energy-model-carve-stage.py`) | [energy-model-carve-2026-12-04.md](energy-model-carve-2026-12-04.md) |
| 5 | Heartbeat names the open phase, its own time and completion (en/de) | `🗑️generated/i` (build: `source-inventory-heartbeat-stage.py`) | [source-inventory-imports-2026-12-04.md](source-inventory-imports-2026-12-04.md) |
| 6 | Verified dependency ownership walk reused per (lane digest, dependency generation) | `🗑️generated/o` (build: `ownership-walk-cache-stage.py`) | [ownership-walk-cache-2026-12-04.md](ownership-walk-cache-2026-12-04.md) |
| 7 | Land and overlay walk: warm marker and sync record survive interruption, journal fence 15 s | `🗑️generated/k` (build: `land-walk-stage.py`) | [land-walk-cost-2026-12-04.md](land-walk-cost-2026-12-04.md) |

## Sequence

0. `python3 -I consumption-oracle-stage.py --dry`, rebuilding the stage if the constraint data moved. Then `repo land 🗑️generated/c` under `nohup`, with no timeout wrapper.
1. `repo stage typecheck 🗑️generated/f`, then `repo stage test 🗑️generated/f`, then `repo land 🗑️generated/f`.
2. TXT:
   - `repo stage lock 🗑️generated/s` (189 of 290 workspaces), then `repo stage typecheck` and `repo stage test`, then limits on the overlay.
   - Timed compiles of contract, editor and runtime, one at a time: `/usr/bin/time -l repo stage cargo <stage> --store=shared --configuration=release -- build -p <pkg> --target wasm32-wasip2`.
   - Keep the split only if the largest of the three beats 1,567 MiB or 66.7 s. Fill in the budget entries listed in the desk-check, then `repo land --rebase <stage>`, because live `📋️build-owners.json` moved.
3. Member split:
   - `repo stage typecheck`, then `repo stage test`.
   - Timed baseline on live, then the timed stage build of the store crate's heaviest consumer.
   - Land only if it improves.
4. Energy:
   - Build the stage with `python3 -I energy-model-carve-stage.py`, after step 2 lands.
   - `repo stage lock`, typecheck, test and limits.
   - Timed baseline on live (8,205 MiB / 318 s), then the root and the three leaves via `stage cargo`.
   - Land only if the peak drops and no leaf becomes the new peak.
5. Heartbeat: `python3 -I source-inventory-heartbeat-stage.py`, then `repo stage typecheck` and `repo stage test` on `🗑️generated/i`, then `repo land` (nohup, no timeout).
6. Ownership-walk cache: build `🗑️generated/o`, then typecheck, test and land; then one timed snapshot verification before and after.
7. Land walk: build `🗑️generated/k`, then typecheck, test and land, ideally first, since it speeds up every later land.
8. Land journal refresh: only after step 7 has landed, `python3 -I land-walk-journal-stage.py --dry`, then without `--dry` to build `🗑️generated/j` (it refuses while k is not live), then `repo stage typecheck`, `repo stage test` and `repo land` on it. Gate writes into the warm overlay are listed after the gates and restored by the next refresh (manifest `dirty`/`open`); a landing killed in the gates makes the next one walk once. Details in `land-walk-cost-2026-12-04.md` section 5.

## Stopped at PAUSE (2026-12-04)

Step 7 (`🗑️generated/k`): stage built, typecheck passed, stage test interrupted with one stage-caused failure (`🎭️stage-run/🧪️tests/🟦️.ts:213`, expects full walk after interrupted refresh; update the test). Not landed. Steps 0, 1, 5 not started.

Note for step 7: stage `k` was patched by hand while paused. Rebuild it from `land-walk-stage.py` (not the hand-patched copy) before typecheck, test and land.

## Landed: step 7 (2026-12-05)

Stage `k`, rollback point `k-20261205T081802-02e7db`; typecheck, suite-law, tests passed.

## Stopped at PAUSE (2026-12-05)

Step 7 landed (`k-20261205T081802-02e7db`). Step 8 was in progress: generator now builds stage `🗑️generated/j` (never `m`); stage `j` built (14 files); `repo stage typecheck` cancelled by the coordinator; no test, no land. Left: step 8 (typecheck, test, land `j`), then 0 (`c`), 1 (`f`), 5 (`i`).

## Landed: step 8 (2026-12-05)

Stage `j`, rollback point `j-20261205T093447-dd1135`.

## Landed: step 0 (2026-12-05)

Stage `c`, rollback point `c-20261205T103145-89c082`.

## Step 1 skipped (2026-12-05)

Stage `f` refused by the tests gate: the end-to-end ingress test fails (`Bounded physical current reset intent required: partition leases entry .../.cache/b/l/image.json is link`), so the machine-state handoff is incomplete. Details in `staged-lock-regeneration-2026-12-04.md`. Not landed.

## State at PAUSE (2026-12-05, fseventsd 20 GB)

Landed: 7 `k-20261205T081802-02e7db`, 8 `j-20261205T093447-dd1135`, 0 `c-20261205T103145-89c082`. Step 1 (`f`): refused by the tests gate (end-to-end ingress, linked leases); the coordinator updated `f` with `Cargo.scrub`; retry not run. Step 5 (`i`): typecheck failed on `🚪️door/📜️script.ts(11,205) TS2345 Property 'signal' is missing` (looks live, not staged); test and land not run. Left: 1 retry, 5 (confirm the typecheck red on live, then test and land). Steps 2, 3, 4, 6 untouched.

## Hold while the release compiles (2026-12-05)

fseventsd was restarted (3.5 MB) and the release is running; no `repo` process of this queue runs until the coordinator pings that the release is through compilation. Edit-only work done meanwhile:

- Step 5: stage `🗑️generated/i` rebuilt from `source-inventory-heartbeat-stage.py` (10 paths); it carries the `signal:controller.signal` fix and the required `signal:AbortSignal` JSDoc. Next: `repo stage typecheck`, `repo stage test`, `repo land`.
- Step 1: desk-checked stage `f`. `stageCargoEnvironmentV1` imports `checkoutSnapshotEnvironmentV1` from the live `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts` (path resolves), drops the empty digest and origin, and sets the root to the overlay and the state to the live `.cache`. The last stage test (`f-test2.log`) was killed by the memory warden, so it proves nothing either way. Next: rerun `repo stage test 🗑️generated/f`, then use the fallback in `staged-lock-regeneration-2026-12-04.md` if linked leases persist.

Order after the ping: 5 (`i`), 1 (`f`), 6 (`o`), then 2, 3, 4.
- Step 6: stage `🗑️generated/o` built from `ownership-walk-cache-stage.py` (2 paths: `🚀️bootstrap/🟦️.ts`, `📸️snapshot/📌️read/🟦️.ts`). Next: typecheck, test, land, then one timed snapshot verification before and after.

## Step 9: Machine-state resolution in every language (added 2026-12-05)

Stage `🗑️generated/r`. Shared `Resolution` vectors (declaration → provisioned `.cache/b` → protected default → `.cache`) run in TS, Go, Rust, mjs and the Python oracle; every path helper and every long-lived daemon resolves through them. Design: [machine-state-selection-rule-2026-12-05.md](machine-state-selection-rule-2026-12-05.md). Never land while a release compiles.

Step 9 status (2026-12-05): stage `r` built with `machine-state-resolution-stage.py` (13 files), and the oracle passes all 22 resolution vectors. Each entry resolves once and exports the result: the door, Go `main` (`ExportMachineState`), Rust `bind_repository` and dashboard `lifecycle::serve`, the warden main and the replica script. The path helpers read only the declaration. After the release:
1. Replace the hand-edited daemon `Cargo.lock` with `repo stage lock 🗑️generated/r`.
2. Run `repo stage typecheck` and `repo stage test`, plus `repo run @semio-tech/repo-launcher-go:test` on the overlay. The 3 machine-state Go reds must turn green; `TestInvocationRepositoryPrefix` belongs to another live change.
3. Run the Rust tests of `🏠️machine-state/🦀️.rs` and the dashboard daemon.
4. `repo land --rebase 🗑️generated/r`.
Closed (2026-12-06): without `--repo` the Rust CLI exports for the discovered checkout (`discover_repo_root`). Stage `r` is rebuilt with 15 files. Details: `machine-state-resolution-stage-2026-12-05.md`.

## Reorder (2026-12-05, 16 GB workers)

Fleet requirement: every unit must build on 16 GB workers, at most 4 GiB peak per unit. The Energy carve (step 4, 8,205 MiB today) is now a must-land and runs FIRST after the release:
1. Stage lock on live.
2. Typecheck, test and limits.
3. The timed baseline, then a timed `stage cargo` per unit.
4. Land only if every unit is under 4,096 MiB.
The design is being re-checked against 4 GiB per unit; an edit-only agent is splitting the mutation leaf further. Stay out of the Energy mutations crate (another agent's stage).

Order after the ping: 4 (Energy, `e`), 5 (`i`), 1 (`f`), 9 (`r`), 6 (`o`), 2 (TXT, `s`), 3 (member, `m`).

Energy design (2026-12-05): 6 leaves (`🏛️own`, `🧬️mut`, `🧵️wire`, `📸️snap`, `🥚️init`, `🧹️disp`) plus the root; dry run passes (17 files). Predicted peak is the cursor authority `🧹️disp`, about 3,400 MiB (up to 4,000); estimates come from one 29 Nov sample, so the timed `stage cargo` per unit decides. Build the stage with `python3 -I energy-model-carve-stage.py` (needs `repo land checkout`) right after the ping.

Energy budget (coordinator, 2026-12-05): hard limit 4,096 MB per unit (16 GB worker, one at a time); 1,536 MB per library unit is a reported goal, and units between the two become `carving` entries with their measured peak. Keep the six-leaf stage `e` if `stage cargo` measures every unit at or below 4 GB. The long-term fix is domain sub-models for the snapshot and mutations (start: the other agent's grouped-mutations stage), designed in `energy-1536-budget-design-2026-12-05.md`.

Energy order (2026-12-05, aligned with the grouped mutations): the other agent's `semio-stages/energy-grouped` lands first. Then:
1. Measure the unsplit initialization crate once.
2. Build and land `e` only if that crate is over 4,096 MB (`e` needs re-measuring, no regeneration; the second land re-locks).
3. Measure `snapshot-state` (unmeasured since its carve; the 4,787 MiB figure predates it). If it is over 4,096, split it along `EnergyModelState`'s 9 branches (design note section 8).
4. Record units between 1,536 and 4,096 MB as carving entries, including `diff` (2,012) and `viewer` (1,939).
