# Undo atomicity in the event-sourced store, 2026-12-22

All from reading source; nothing compiled or run. `M` = `🧰️framework/🛍️products/💻️os/🔨️modules`, `E` = `M/🏪️store/⚙️engine/📥️lifted/🏪️store`,
`L` = `M/🏪️store/⚙️engine/🎞️live/📥️lifted/🏪️store`, `O` = `M/🏪️store/⚙️engine/🧱️store-components/📥️lifted/🏪️store`, `R` = `M/🏪️store/🔁️replay`.

## The fact that changes the question

**Store undo never applies inverse mutations.** It authors one `Revert { mutation_ids }` history transition naming every
operation of the edit (`E/↩️supersede-undo-redo-and-backbone-pump/🦀️.rs:211-217`); redo authors one `Reinstate` (`:222`). The
document is then the fold of the remaining forwards: the tail case restores the previous snapshot
(`L/📣️replay-invalidation-announcements-and-transactions/🦀️.rs`, `tail_step` `:281`, `adopt_tail_step` below it), any other case
replays in `Report` mode (`L/🎞️event-sourced-history-reprojection/🦀️.rs:129,254`). So no inverse guard runs at undo, and undo is
never refused because someone else built on the step.

## 1. Partial application

| Case | Result | Source |
|---|---|---|
| Undo | All or nothing: one transition; a failed projection removes it again. | `E/↩️…:217`, `E/🚦️cursor-admission-dispatch-and-apply-batch/🦀️.rs` `install_transitions` |
| Redo | All or nothing as a step. A later edit between undo and redo makes it a `Report` replay, where single operations of the redone edit can fold as no-ops (below). | `E/↩️…:222` |
| First apply, editor gesture (batched publication) | Atomic. A refused item cancels the whole publication, at any merge policy. | `M/🏪️store/📬️paged-one-item/❄️cold-apply/🦀️.rs:230-236`; law `M/🏪️store/🧪️tests/🌈️bin-03/🔬️unit/📚️batch-publication-and-stamped-clock-laws/🦀️.rs:233-255` |
| First apply, `ArtifactCommand::Apply` | Atomic under `Normal` (default) and `Vigilant`; `LaissezFaire` skips the refused operation and keeps the others. | `O/📬️store-owners-batch-fold-and-history/🦀️.rs:415-470` |
| Reprojection of this replica's history (remote event sorted earlier, interior undo) | **Not atomic.** Each operation is judged alone; a refused one is a no-op, its siblings apply. | `R/🧮️effective-operations-and-folds/🦀️.rs:201,267`; `R/⏩️replay-owned-state-operations/🦀️.rs:419-500,697-719` |
| Another client | **Not atomic.** One envelope per mutation is sent, and each becomes its own edit there; `Normal` quarantines one and accepts the next. | `O/📒️store-log-operations/🦀️.rs:263`, `M/🏪️store/📒️ledger/🦀️.rs:539-545`, `M/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs:1123`, `R/⏩️…:171` |

The one-undo-step law (200 operations, one `Undo`, one `Redo`) is at the batch law file `:70-121`. No new law was added: both
atomicity laws exist. Cross-document group undo is best effort by design and skips members (`M/🏪️store/🧩️composition/🦀️.rs:853`).

## 2. Empty mutations

- **Recorded:** yes, every forward is kept whatever its diff (`O/📬️…:415-460`, `❄️cold-apply/🦀️.rs:236-244`).
- **Inverted:** no. The derived aggregate `inverse` returns nothing when the diff is empty and no foreign step exists
  (`M/🗣️dsl/✨️derive/🔁️mutations-expansion/🦀️.rs:363`, `admit_inverse`), and `XlsxMutation` derives it.
- **Guard run at undo:** no, for both reasons (no inverse, and undo runs none).

The premise "add-sheet-parts is always emitted as guard" is false. The empty mutation is harmless and was left.

## What undo of an insertion or duplicate really does in multi-user use

It withdraws the whole gesture. The other user's later edits replay without it: an edit on the removed copy folds as a no-op
with a message and returns on redo. Nothing is half undone in the gesture itself.

So the guards of `add-sheet-parts`, `set-sheet-drawing` and `set-document-settings`, and the laws
`a_duplicate_is_undone_by_identity_or_refused_once_others_built_on_it` (refusing rows) and
`an_insertion_is_undone_although_another_user_inserted_meanwhile`, describe **applying the inverse mutation by hand**, which the
editor's undo never does. Do not report "undo is refused" as product behaviour. The "undo can be refused in multi-user use" and
"atomic undo" doubts of `review-7-objects.md` do not apply to store undo.

Ordering or combining at XLSX level cannot make undo refuse, so none was done.

## Store defect and proposal (not implemented)

**Defect.** The unit of a gesture is lost on the wire and in replay: a gesture can be half applied on another client or after a
reprojection.

**XLSX exposure (inferred).** Duplicate is insert-sheet, add-sheet-parts, set-document-settings (local names by position). If
insert-sheet is refused on replay while `definedNames` still reads as recorded (another user took the copy's name without
changing the names), the parts step is refused too unless the minted path exists, but the names step applies and scopes the
names to whichever sheet holds position source+1.

**Proposal.**
1. Carry the gesture identity in every envelope (`MutationMeta.group_id` or the transaction ref) and let ingest rebuild one
   `Edit` per gesture, or send gestures through the existing atomic backbone frame (`ingest_verified_atomic_edit`).
2. In both replay modes, stage an edit's operations against a candidate and drop the whole candidate if the policy rejects any
   of them; `Report` records every message and marks the edit refused as a whole.
3. If "undo is refused when others built on it" is wanted, make it a store rule: a dry run of the history without the edit
   (`dry_run`), refusing the `Revert` when a foreign edit gains an error. That needs no per-mutation inverse guard.
4. Law: two replicas, a three-operation gesture whose first operation is refused on one; both show all or none.

## 3. Refusal language

- Command refusals: `Fault` with a code and the text chosen by the session locale, plus the code in `fault_notices` with en and de
  (`✏️editor/🗂️sheets/🦀️.rs` `fault`, `✏️editor/🧭️edit-rules/🦀️.rs` `xlsx_edit_fault_notices`).
- Mutation outcomes: the frozen `mutation.*` code is localized by the reader (`M/🔌️plugin/🎮️command/🛬️lifted/⏪️time-travel/🦀️.rs:903-907`,
  `🧰️framework/🔨️modules/🎠️kernel/🏷️notice-labels/🟦️.ts:51`); the message is a one-language diagnostic, English like its neighbours.

**Fixed:** `UNDO_DEPENDENT` and `UNDO_CHANGED` are English only; the sheets law now expects `Undo refused:`.

**Open:** a gesture refused at first apply in the batched path returns the generic "cold mutation produced a refused semantic
outcome" (`❄️cold-apply/🦀️.rs:234`). Whether the leaf's message reaches the shell from there was not traced.

## Files changed (in `Z/integration-7/tree`)

- `B/🧬️schema/🧬️mutations/🖼️drawings/🦀️.rs`
- `B/✏️editor/🗂️sheets/🧪️tests/🦀️.rs`

Not compiled or run; `rustfmt` is not available from the scratch tree (no rustup default there).
