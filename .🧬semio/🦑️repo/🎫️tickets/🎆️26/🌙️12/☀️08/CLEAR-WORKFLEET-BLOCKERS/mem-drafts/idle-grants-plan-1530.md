# Idle grants, fast refusal, one memory model (triage 1530 #6, flight 89)

Status: plan only, nothing written to the product. Starts after the current run queue (seq.sh, seq2.sh) is done.

## What the code already has (read, not run)

- `servingHostMegabytesV1` and `memory.serving` (afterMilliseconds 60000, keepMegabytes 512, keepBasisPoints 15000): a resident `interactive-service` grant that declared `servingSinceMs` is charged at what it holds after its build. A dev server still blocks when it never declares `servingSinceMs`, when its operation is not `interactive-service`, or when it is not charged down by the ledger but still holds its full reservation as an obstacle for a request that needs more than what the charge frees.
- `idleHostMegabytesV1` (`memory.idle`): charges a grant that held under `observedBasisPoints` of its reservation for `afterMilliseconds` at a keep value; `idleHostReportV1` names it idle or orphaned in `repo capacity status`.
- `wait.classPreempt` (afterMilliseconds 15000, victimLimit 4): preempts by priority class, not by idleness.
- Warden: `HostWardenOwnershipV1` carries compressed, swap and `backingMegabytes`; the gate charges `memory.pressureCharge` (compressedBasisPoints, swapBasisPoints, swapTolerated, maximum). Two separate formulas.

## Gaps and the rule to add (schema first, TS and Rust twins, vectors, independent oracle)

1. Lease with idle preemption. A grant of a long-lived kind carries a lease (`memory.lease`: `idleAfterMilliseconds`, `preemptAfterMilliseconds`). A grant whose tree held under the idle share for `idleAfterMilliseconds` and that a waiter cannot fit beside is preempted through the existing preemption path (`handle.preempted`) after `preemptAfterMilliseconds` of that waiter's wait; a serving grant switches to a light grant after its build (`servingSinceMs` declared by the launcher, the service keeps `lightLane` only). Vector: dev server 1500 MB serving, waiter that needs 2000 MB, host short by 1000 MB: before N minutes waiter waits, after N minutes the idle grant is preempted and the waiter admitted; a busy grant is never preempted by idleness.
2. Waiter names the blocker. Overlaps with lane WRV (foreign holder names in the refusal text): the text key `capacity.wait.blocked-by-idle` (en/de) carries grant id, owner (session or holder) and idle minutes, printed once the wait passed `wait.blockerNamedAfterMilliseconds`. Check with WRV before writing, to share one text key family.
3. Fast refusal. `decideHostCapacityV1` gets the feasibility test "least need exceeds total minus floor minus reserve minus the grants that are not ours (unmanaged) even when every long-lived grant of ours ends": refuse at once with reason `never-fits-long-lived`, never after the wait bound. Existing `unreachable`/`unreachableMilliseconds` waits are the slow path to replace for this case. Vector: 16 GB host, request larger than the room without our grants, refused at the first decision, with `waitedMilliseconds` 0.
4. One memory model. Move the backing-store pressure formula (compressed plus swap, the owned share) to one function `hostBackingPressureMegabytesV1(policy, sample)` in the decision module; the gate's `pressureCharge` and the warden's ladder both call it; Rust twin in the decision crate and the warden crate. Vector: the same sample gives the same number on both sides; a sample where the gate admitted and the warden killed becomes a fixture that is refused at the gate.

## Order (each item: red vector first, then code, GREEN line with test paths)

item 3 (smallest, independent), item 4 (one function), item 1 (policy field `memory.lease`, decision and gate), item 2 after WRV's text keys land.
