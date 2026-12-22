# setCamera `interactive-job.cancelled` (German acceptance, acc-dec22c)

## Status
Root cause not proven. Intermittent: acc-dec22c/de failed after `paste`, the acc-dec22d/de rerun passed.

## Evidence
- The fault comes from `cancelled_publication_fault` (`🔌️plugin/🧵️retained-command/🔄️full-operation/📃️mounted/🦀️.rs`, lines 313 and 367). Two messages share the code: `typed-operation cancelled before its next publication unit` and `latest-wins command admission cancelled or rejected before worker publication`. The shell logged only the code, so the run cannot tell them apart.
- Latest-wins supersession is unlikely: Draw declares no `latest_wins_target`, and the default is `None`.
- Candidates, unverified: admission refused or slot reservation lost (`🖱️inline-interaction-and-latest-wins/🦀️.rs`, lines 105-139), which may hide a real fault behind the generic cancelled page; or another operation cancelling the document's cancellation slot (`♻️cancellation/🎟️issuer/🦀️.rs`, line 99).
- The report also shows a visible "Die Aktion wurde abgebrochen" notice. Tick inputs do not notify, so another input may have been cancelled too.

## Decision
No reclassification. An earlier draft demoting every cancelled camera tick to debug was reverted: it would hide this.

## Change (diagnostic only)
The refusal console line now appends the fault message.
- `📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎯️input-ledger/🟦️.ts`
- `📺️renderer/🧑‍🎨engine/🧪️tests/🎯️input-ledger/🟦️.ts`
- `📺️renderer/🧑‍🎨engine/🧪️tests/🧫️fixtures/input-refusal-text.json`

input-ledger test: 57 passed. Typecheck not run (the MCP connection closed). No guest rebuild needed.

## Next
Relaunch the playground and repeat the German acceptance until it fails again; the message names the path.

## Addendum: swallowed admission error (read from source, not run)
Defect in `🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🖱️inline-interaction-and-latest-wins/🦀️.rs`:
- Lines 108 and 137 store a real error in `pending.fault`, set `closing` and cancel the lease.
- The close steps retire `pending.fault` (`🎮️command/📥️admission/🦀️.rs`, lines 389-390); `command_owners_are_empty` needs it gone before the result page is built.
- The page is then built with `terminal_fault: refusal` (from the bounded owner only) and `AdmissionCancelled` (line 227). Error code and text are lost; the shell sees `interactive-job.cancelled`.

Ruled out: another command superseding the camera tick. `admit_original_lease` uses `begin_keyed`; only the unkeyed `begin` cancels the previous operation of a document.
Still possible for the failed run: this defect, a lost slot reservation (lines 119-126), or a cancelled document scope. The failed run logged only the code, so it cannot decide.

### Fix (applied Dec 22 15:06, after the launch froze cut `0151f96099ba`; not compiled yet)
- `🎮️command/📥️admission/🦀️.rs`: `PendingLatestWinsCommand` keeps `refusal`, a bounded copy of the error. `quote_refusal` fills it only when no cancel came first.
- `🖱️inline-interaction-and-latest-wins/🦀️.rs`: both places that store `fault` call `quote_refusal`; a page built without a publication uses the copy as terminal fault with reason `Fault`.
- `📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs`: starts the new field empty.
- Test `a_refused_admission_keeps_its_own_fault_and_a_cancelled_one_stays_cancelled` with three shared cases (`refusedAdmission` in `🔗️tool-latest-wins-integration.json`): refused, document cancelled first, user cancelled first. The source check for the failed start now also requires `quote_refusal`.

An existing test already states the intent: a failed start "closes its pending command with a typed fault".
The test sets the error itself; it does not provoke a refusal through the real capture path.
