# Guarded Receipt Forwarding: Source Custody

## Verified ownership

The plugin reactor context call receipt Rust source dispatch_header_step obtains an actual OriginalActorCall from dispatch_core_wire_step, then matches only call.result. Early Ok(None) and the outer semantic-error branch discard input, receipt_spent and work_units_spent. Inner semantic failure may instead be captured and published as a normal failure header.

OriginalSourceHeaderReceipt::prepare_step binds its own address, actual Source identity and borrowed Source binding. It preissues the loan, clear, returned and accepted destinations and prepares exposure and guard permits. capture_loan_step needs those destinations and a ready publisher. complete_header_step checks physical work and copy costs before yielding a pointer and length. hand_back checks the address, preissued places, loan state and exact pointer/length. accept_return_step settles the witnesses, requests actual Source acceptance, compares returned and accepted tokens and only then retires the receipt. These resources cannot carry an early result before preparation or publication.

The actor retained-turn context makes OriginalActorCall fields public and its receipt() calls scalar input.return_original. Neither proves preissued Source redemption. borrow_pending_context checks the exact held operation, generation and epoch and borrows the same context without admitting a replacement. This is a candidate building block for a same-epoch continuation, not itself proof of a funded continuation: its budget, effects, work, reentrancy, lifetime and issuer reconciliation require explicit design and tests.

## Mechanical next step

Before changing guarded dispatch or owned exports, define a bounded pending outcome with a Source-owned prequalified destination and separately preissued continuation budget. Issuance must precede any operation that can spend and return pending, including bootstrap and Source preparation. Preserve actual issued input, all physical progress axes, work, semantic classification and prior bootstrap effects. Hold the entry and original ordinary epoch while outstanding. Continue only on the same live Source and exact original identity; account for every continuation effect and protect the pending outcome until a Source-issued acceptance witness has been verified by the issuer and local owner. Recover an ambiguous acknowledgement using that same identity; reject duplicate, cross-Source and cross-entry return. Do not create a new ordinary epoch or substitute a scalar escrow count for the witness. Preserve existing successful header, exact pointer handback and SRE acknowledgement.

The destination itself needs paid birth, writes, guard, publication, return, acceptance and retirement, including an early yield before existing header destinations exist. Establish its reserve and failure closure before wiring it. Investigate whether borrow_pending_context can consume a preissued budget without double-counting prior effects; do not assume the existing API authorizes that budget or its host transport. Update the owned ABI and browser/kernel owners together once proved.

## Tests to write before implementation

1. At the real guarded wrapper and owned export, force nonzero physical copy and work followed by early pending before the SRE header is ready. Observe exact issued identity and all physical axes from actual publication, independently decode it, verify exact physical handback and Source acceptance, settle each owner once, and only then resume with a new epoch.
2. Repeat for an outer semantic failure after spend and retain its original cause and fencing until paid retirement. Separately force genuine authority refusal, insufficient destination birth, insufficient acceptance, and cancellation: verify no unissued capability is manufactured and every actual effect remains accountable.
3. Withhold issuer decision, lose a committed reply, retry using the same identity, and reject replay, altered input, wrong Source, entry, generation, epoch and pointer/length. Assert both owners remain fenced until the same authenticated decision is applied exactly once.
4. Exercise actual Source-funded preissued redemption whose physical copies exceed fresh grant. Preserve physical count and show scalar return_original still refuses it; only authenticated escrow-aware owners may reconcile the actual ordered redemption.
5. Exercise SAB1 bootstrap, SBT1 transition, ordinary successful guarded header, subsequent acknowledged SRE publication and final retirement with no lost bootstrap spend. Check actual publication bytes against an independent decoder and stock arithmetic against an independent implementation.

The existing producer test passed as documented in guarded-source-acceptance-boundary.md; none of these proposed tests is claimed to pass. No Cargo build was started for this audit.
