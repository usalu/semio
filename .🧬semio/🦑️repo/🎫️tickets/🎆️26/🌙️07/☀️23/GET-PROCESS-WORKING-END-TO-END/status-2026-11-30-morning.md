# Status 2026-11-30 08:15 (Process Plugin End to End)

Follow-up to `status-2026-11-29-night.md`.

## Hubs
- 04:58 hub `9e42ffcc` (selection readback, OwnershipLimit, import, refusal fixes). Acceptance `m0500` on it: `store-readback-lost`/`persist-skipped` and `OwnershipLimit` gone in every scenario. New noise: a `/*TEMPDIAG*/ VPHASE` eprintln from kernel diagnosis in `brep/💡️queries/✅validation/🦀️.rs:894` (removed).
- 08:08 hub `9a1955d1` (no VPHASE). Full acceptance `n0810` (ts + hub + browser) running.

## Product and harness work in flight
- Framework laws (depthless quote refusal, vortex readback law): `framework-laws-green.md` (pending runs).
- Kernel audit re-tightening: `kernel-tests-retightened.md` (pending).
- OBJ/STL-imported stock preview: law exists (commit a3fa1c8), STL variant and run pending: `mesh-stock-preview.md`.
- Harness: Increase via actions preload, BiDi port reaping, free canvas point hit test, world/machines `covered by` diagnostics: `harness-h1.md`.
- Panels P2 (virtualised Workshop tree, harness) and docs D12 (stale navbar picker after action-form example load, product defect being fixed): `panels-docs-p1.md`.

## Fundamental infrastructure issues found and handled
1. Disk full (ENOSPC) killed builds and agents: freed 40+ GB (`repo cache gc`, stale ticket outputs).
2. Capacity gate deadlock: an aged head that can never fit (7 GB on a host that never has 9 GB free) blocked all backfill forever. Fixed (`capacity-unachievable-head.md`); oversize requests resubmitted at <=4.5 GB.
3. semio MCP catalog generate at session start held ~7.7 GB for 35+ min while unused; stopped.
4. Repo service `graph-plan` never converges while build-infra sources change (50 replicated machines), reserves 6.6 GB, peaks 9 GB, starves everything for hours (`graph-plan-throughput.md`). Killed three times to admit the hub build. Root fix (pin build-infra inputs per plan, bounded rounds) implemented, tests pending (`graph-plan-pinning.md`); service restart needed to load it once tests pass.

## Next
n0810 results → fix remaining failures → final hub rebuild with navbar-picker, mesh and kernel fixes → final acceptance incl. native rust suites → close.
