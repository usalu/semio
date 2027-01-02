# Typed publication compiler source budget

The live picker publication work exceeded the 262,144-byte compiler source limit by 2,410 bytes. The affected source notes are preserved below. The Rust code and fixtures are byte-identical after excluding the replaced documentation comments.

## 🏃️mounted-run-and-pump

🏃️ Drives ONE mounted operation's publication ladder for a bounded slice of this continuation
unit — the exact twin of the slice [`Self::drive_typed_operation_worker`] gives a Worker-stage
operation and [`Self::retire_typed_operation_run`] gives a retiring one, for the publication
state machine that sits between them.

🧾️ Every ladder step — install the taken completion, stage the batch, prepare one item, fold
it, retire its preparation owner, validate the cursor, preflight the commit, commit, mint the
receipt — used to be its own host round trip, because the caller is driven once per reactor
turn and the store's grant pages one item per call. One `deleteSelection` on a ONE-object
document therefore cost 104–235 round trips (wave B44 §2.3): a document-INDEPENDENT constant
that alone burns seconds of a 30-second interaction budget, and the reason a `setCamera` on a
document it never reads cost 2.3 s.

🛑️ The run stops on exactly the protocol's own bounds and on nothing else: a queued result page
the host must acknowledge before the operation may continue (`stage` leaves `Publishing`), a
completion that is not ready yet so nothing is staged to advance, [`TYPED_OPERATION_PUBLICATION_PUMPS`],
and [`interactive_turn_worker_wall_reached`]. Ticket 26/09/02/PUZZLE-3D-END-TO-END wave B54.

## 🖱️inline-interaction-and-latest-wins

🔀️ Ticket 26/09/16/INPUT-CAUSALITY-LEDGER §2 C — the typed-operation twin of
`dispatch_emit`'s inline interaction fold, for the ladder every app command
(`dispatch_typed_command_inner`) and retained tool publishes through and that never enters
`dispatch_emit`. Peels every interaction verb out of the retained emit's effect list as ONE
unit (the same one-transition-per-domain reasoning as the `InteractionWrite` unit above),
applies each through `apply_interaction_verb`, and widens the emit's `ui_scope` with the
verbs' app-declared refresh scopes so the `Ui` page and the completion witness — published
later in this same ladder — already carry them. No result page is queued: the host has
nothing to acknowledge, because the verb it used to be asked to replay never leaves the
reactor, and the ladder simply continues with the remaining effects next pump.

🩹 A verb that could not be applied is reported on the runtime's `[TRACE]` diagnostics line
and dropped — the typed ladder has no `InvocationResult.diagnostics` lane (its only fault
lane is terminal), and failing the carrying command for a pick that already happened is
exactly what `fold_inline_interaction_verbs` exists to prevent.

## ♻️retirement

♻️ Drives ONE retiring typed operation for a bounded slice of this turn, the exact twin of the
slice [`Self::drive_typed_operation_worker`] gives a Worker-stage operation — same ladder, same
owner, same `INTERACTIVE_TURN_WORKER_PUMPS`/`interactive_turn_worker_wall_reached` bound. Without it a
`Retiring` operation answered `has_runnable_typed_operations` forever while the turn driver advanced nothing
for it: the slot was released only by `maintenance_step` stage 0 of [`MAINTENANCE_STAGES`], one
unit per rotation on the shared live-cleanup job, so a sustained action rate filled all
[`ARTIFACT_LIVE_OUTPUT_SLOTS`] classes and every later action was refused
`interactive-job.typed-operation-capacity`.
🧾️ One publication window batches direct units while the turn grant funds and each call progresses, and ends with the granted run whose original receipt carries the window's direct progress; every unit is funded from what the same turn authority has left, so the receipt never exceeds it.

## 🔁️stall-witness-and-unit-advance

♻️ A retiring operation answers `has_runnable_typed_operations`, so the turn driver that reports it
runnable must be the one that releases its slot — see [`Self::retire_typed_operation_run`].

🕹️ "After EVERY artifact (document) dispatch, re-derive fresh topology and prune any
selection/hover id no longer present" — the clause `dispatch_emit_inner` carries, which
the migrated publication ladder never reaches (see the emit backstops above it). A
migrated dispatch's document change lands on the Artifact lane, so this is where the
revalidation belongs; `mounted` is out of the registry here, so the async pass is free
to borrow the app, and the flag makes it exactly one pass per operation.
