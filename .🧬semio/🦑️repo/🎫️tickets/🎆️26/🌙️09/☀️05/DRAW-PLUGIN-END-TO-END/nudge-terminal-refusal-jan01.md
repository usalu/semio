# Held nudge terminal refusal

The shell closes a held chord on commit even if the command faults. The mounted bounded command clones a window-held press before dispatch; a failed commit formerly returned before saving the changed session, leaving the global held preview and allowing its distance to contaminate a later press. The failure cleanup now removes only the exact instance, window, document and observed turn for terminal commit/cancel; a failed repeat preserves its prior preview. The same terminal cleanup applies when text editing or an open draft intercepts the key. A newer held turn is not removed. Faults remain faults and no document mutation is synthesized.

Changed production paths:

- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/✏️editor/🪆️1-any/🎮️commands/🖱️canvas-pointer-down/🖌️drawing-session/🦀️.rs`
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧾️bounded-commands/🦀️.rs`
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️gesture-operation-owner/🦀️.rs`
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️gesture-operation-owner/nudge-failure.json`

The shared fixture tests exact turn, document, and window isolation. `nudge-failure-law.test.ts` uses independent SQLite deletion against the fixture and checks the production wiring; it passed. `held-chord-oracle.ts` passed eight existing shell cases. The native Rust test and mounted UI were not run.

## Remaining repaint obligation

This does not yet guarantee immediate visual cleanup. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔄️full-operation/🦀️.rs` captures a worker Fault independently of any UI obligation. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs` reserves a fault/cancellation result without a UI page. Furthermore, `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/👷️jobs/📥️staging/🧾️typed-operations/🦀️.rs` directly queues the page for a publication fault, bypassing that branch. A broad redraw prototype was removed: it lacked the live-preview proof and did not handle the direct route.

A complete solution needs an operation-scoped, funded failure UI obligation tied to the exact live held preview, retained across worker fault and rejected publication, then a UI page and acknowledgement before the unchanged terminal fault page. It must not clear a newer turn or pretend a rejected mutation committed. Cancellation before the worker has captured a held turn cannot prove which preview it owns and remains separate. No framework production edits remain from this investigation.

## Protocol test-first slice

The neutral fixture `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/📃️page-admission/failure-ui.json` specifies armed fault, ordinary fault, armed success, and ordinary cancellation pages. `failure-ui.test.ts` uses SQLite to assert one outstanding page and requires acknowledgement before a subsequent page. It passes; the mounted operation test is explicitly marked TODO and does not claim integration coverage. Implementation requires a funded one-shot obligation in the original completion cell and its birth, arming by the Draw work only after observing the live press, receipt consumption in mounted publication, and deferral of direct worker and publication fault framing. The existing immutable fault payload and exact operation token must survive this handoff. No completion-cell or mounted framework production changes were made.

## Follow-up: real reducer failure fixtures

`✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🕹️nudge-selection/🧪️tests/🧫️fixtures/⏸️hold.json` now contains locked and hidden target changes between held step and commit. The neighboring `🔬️unit/🦀️.rs` drives the real reducer, asserts its original error and unchanged document, then verifies a new press starts at one step. The Rust test is unrun; the shell oracle still passes eight cases and both SQLite reference tests pass, with one mounted repaint test TODO.

The Draw gesture owner and bounded-command paths have no independently publishable repaint or dirty-scope channel on reducer failure. The typed publication branch at `typed-operation-unit/🦀️.rs:413` maps `Emit(Err(..), ..)` to the fault lane directly. `fault_typed_operation_worker` and `fault_typed_operation_publication_with` immediately queue the terminal page as well. A safe implementation must add and fund a one-shot operation-owned UI obligation, preserve it across worker and direct publication faults, wait for the UI page acknowledgement, and then publish the original bounded fault. Implementing this requires coordinated edits to the completion owner birth/retirement and mounted fault protocol; a Draw-only redraw would either lose the fault or be speculative. No broad repaint was introduced.

## Recheck of the existing worker fault branch

The current retained-command worker maps a plain reducer refusal into its canonical worker fault. The full-operation capture sets `ui_pending` before cancelling the lease, and the mounted cancellation branch reserves a funded UI page before reserving the original fault page. This is a source trace (`20270101T122148890Z-58570-9zf861`, `20270101T122200955Z-59591-b13tft`); the browser paint and native delivery order remain unverified. It applies to the canonical worker outcome and does not establish repaint for structural faults that go directly through the worker/publication fault helpers. No new repaint obligation was added.
