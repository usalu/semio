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
