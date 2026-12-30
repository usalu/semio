# Mandatory host plan: recommendation

Recommendation: **complete it, in both languages** (not built yet).

## What exists

| Part | TypeScript | Rust |
| --- | --- | --- |
| Producer of the request (`mandatoryPlan`, `minimumMegabytes`) | `sizeHostRequestV1` emits it when a target envelope matches | none needed (reads the request) |
| Never/wait split for an impossible plan | follows from `minimumMegabytes` | same, unwired test `funded-plan/🦀️.rs` |
| Grant field `mandatoryMegabytes` (schema: floor kept until release or hand-off) | **nothing writes or reads it** | read by `💳️charge`, `🤲️lend`, `🎫️gate/📜️receipt`; **nothing writes it** |
| `fundedHostPlanV1`, `mandatoryShrinkTargetV1` | missing (the test imports them) | none |

`mandatoryPlan` itself is read by nobody. What matters is the grant floor it should produce.

## Why complete and not remove

- A mandatory envelope means the work cannot run smaller than the plan. Without the floor an admitted grant can be shrunk, lent or charged as idle below it, and the freed memory is handed to another job: the over-commitment the gate exists to prevent.
- The Rust half (charge, lend, receipt) already honours the floor. Removing it throws that away; adding the writer is the smaller step.
- Removing is only right if envelopes are meant to be advice. The request side (`perJob=mandatory?declared:…`, never clamped to the host) says they are not.

## Steps

1. Shared cases first: admit a mandatory request, expect `mandatoryMegabytes = minimumMegabytes` on the grant; shrink, lend and idle cases keep the floor.
2. Write the field where the grant is admitted (TS gate and Rust gate); keep it across resize and hand-off.
3. `mandatoryShrinkTargetV1` and `fundedHostPlanV1` in TS as the funded-plan test describes; TS charge/lend honour the floor like Rust.
4. Wire both `funded-plan` test files into their runners.

## History

`git log -S mandatoryPlan` only finds squashed commits (`a4148354808`, `eb2e735fa3c`, `1495e8afd44`); `95907161be5` has the design note with `Grant.mandatoryMegabytes`. No commit shows a deliberate removal of the writer, so the reading "never finished or lost in a merge" is an inference.
