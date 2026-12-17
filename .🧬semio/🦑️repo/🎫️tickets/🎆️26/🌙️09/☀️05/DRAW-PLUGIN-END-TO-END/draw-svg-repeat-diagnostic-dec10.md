# Repeat SVG Import Diagnostic — December 10

The observed 48→PDF→192 sequence succeeds in the dedicated control on cfc7f351, while a broader sequence with edits, copy/cut, persistence, reload and reconnect did not complete its later 192 import. The staged XML work in this ticket was never mounted and cannot cause that observation. No root cause is established.

The first successful SVG import returns LoadDocument with a newly constructed empty operation log in drawing_reset_document_effect at Draw editor interaction/🦀️.rs:180. Its imported snapshot should therefore not carry earlier edit operations, although host session, operation, gate and persistence custody can remain different.

Probe the actual sequence, ordered by evidence: selected-file-operations/🟦️.ts:13–24 for the count of matching open-document entries, lease and startedTypedOperationV1 response; Draw import-svg/🧵️admission/🦀️.rs:28–38 for constructor entry, job done and returned LoadDocument; ShellHost document-load-effects/🟦️.ts:43–47 and :63–69 for current owner, instance, owned-load admission, archive progress and loaded result; operation-settle/🟦️.ts:86–90 for the silent refusal cases current owner false, capacity exhausted, active duplicate or prior committed key. These stages distinguish missing dispatch/admission, guest work, silent host refusal and stalled archive load without assuming a cause.

A further prior-history-sensitive post-publication wait is in hub-port-and-document-backbone/🟦️.ts:240–264: the attached route retires entry.port, enters entry.replacements.replace, then replaceAttachedDocumentV1 (dialog-origin/🛂️admission/📄️document/🟦️.ts:235–245) awaits that retirement inside the document attachment lane before archive loading starts. Compare retirement settlement, lane admission, exact() and first archive-load status between control and broad sequence. This is a plausible wait, not a confirmed cause.


## Archive RPC trace

The observed second 192-shape file corresponds to host effect operation 1216 and archive operation 505, not an earlier unrelated operation. The latter was admitted with Done, remained running at 131/139 through at least 70 polled sends, then reported fault 1390/1398 at seq 572 and was acknowledged at seq 573. Fault bytes were omitted by the trace. The 131 count is not a phase id: document_archive_load_completed sums settled, fold, stage, member and decoded counts; status adds the maximum observed replacement decode count. Capture and decode the fault to identify the actual terminal cause.

The host ArchiveTransfer.drive waits for a seq-matched ReplyLedger.send at each command; no polling occurs before admission Done. The guest poll only observes registry state; separately scheduled maintenance stages 24 and 14 drive archive and store replacement. Its stall policy expires an unchanged live progress count at 30 seconds or 64 polls, whichever is first. After fault or cancellation live becomes false and cleanup may continue before terminal status. Existing turn-settle code documents prior polling starvation behind more-work; the queue-yield condition additionally requires drainOperations and no outstanding acknowledgement or deferred events. Probe the sent/replied sequence, actual status and fault, as well as document_load_diagnostic and maintenance trail, before changing gate behavior.

## Mounted archive load outcome

The instrumented broad Chromium journey repeatedly completed selected-file dispatch, accepted the replacement effect, retired the previous attached port, and entered the attachment lane for the second 192-shape import. Its 7,590-byte Pack and 243-byte SPR archive command received Done. Polls continued at 131 of 139 until the guest returned a terminal fault. The host accepted the terminal acknowledgement. The same receipt-pinned Wasm served both before and after the diagnostic browser journey.

The guest fault decoded as `plugin.document-load.failed` after 21.06 seconds. The archive was awaiting members of a store replacement in Initializing with no active worker and a funded displayed capacity quote of 27,424 bytes. The maintenance trail repeatedly showed stages 14 waiting, 15 progressing, and 24 locally item-starved, while the top-level grant still offered over two billion items. The current investigation tracks the nested initializer loan and its work progress. The old port had already settled, so the first attachment retirement hypothesis has been ruled out in the observed run.

## Worker admission and local budget

The observed 14w is consistent with the initializer returning AwaitingInput, but the trace does not include that result reason. When the source is admission-pending, drive_initializer returns this status exactly when admit_pending records no retained progress. The session birth entrance requires one item, not sixteen; its retirement-slot search records one item even when a slot is occupied. Consequently a paid search cannot itself explain repeated zero-progress waits. Preparation may instead be waiting for its original cancellation alias; nested authority or frame allocation may also be denied.

The diagnostic currently prints the global context grant and aggregate capacity quote. It does not expose the per-unit loan, worker_admission_phase, worker_idle_since_us, or session_rejected.admission_phases(). The source invokes drive_initializer(cx, grant) with the stage-local grant, which is not established by the global diagnostic. Capture those fields together with cx.retained_grant() and cx.should_yield() at the initializer wait before changing the timer or scheduling policy.

Stage 15 executes mounted job close while archive ingress blocks pending effects. A positive stage 15 return proves some paid cleanup, but does not by itself prove progress of this initializer; resetting the archive poll watchdog from arbitrary stage 15 activity can hide a genuine deadlock.

A guarded staged diagnostic generator now validates three exact live anchors across two files. It adds the real stage-14 wait reason and both local and context grants to the existing bounded stall ring, plus the current worker admission phases and idle timestamp to the fault message. Its default mode validates without modifying production sources; source application and compilation remain coordinated with the active build.

The session birth authority preparation includes a return receiver claim. That claim may require at least three remaining lifetime return items, a table row and sufficient local copy allowance. These are separate resources from the stage-local item count and the outer authority capacity quote; the trace does not yet establish which one caused the observed wait.

## Staged poll witness repair

The poll witness is independent of the maintenance wait witness. Previously a paid dependency step reset only the maintenance wait, so repeated polls of an unchanged completed count could expire even while archive-dependent close work continued. The guarded candidate resets both witnesses only after paid archive or replacement/snapshot dependency progress, and after mounted close progress when document ingress actually blocks pending effects. A terminal or idle pass does not imply progress. After the last real dependency progress, unchanged polls still expire at the existing limit.

The neutral corpus now exercises repeated 64-poll intervals with the same completed count and a final 65-poll true stall. The repo-light pinned compiler ran the extracted actual staged tracker, original StallWait, and staged ladder classifier: three tests passed. SQLite independently checked the stage classifier. This is a focused isolated-source test, not a component build or browser validation. The diagnostic and fix are separate guarded generators; neither has edited live sources.

Reverting only the extracted progress method to the former maintenance-only reset makes both new poll cases fail, while the staged implementation passes them.

## Cargo planning source boundary

The fresh-lane log contains a top-level process.source.boundary-exceeded, not a stale descriptor: the Draw editor crate consumed 259485 bytes before clipboard metadata, whose 3466 bytes made 262951 against the 262144-byte aggregate cap. The lower-level read refusal correctly reported the 2659-byte remainder. The cap was not raised.

The clipboard metadata table now belongs to the existing editor interaction clipboard module, which already owns its constants, value, paged-list, and decoding dependencies. The editor job imports that table and its neutral-fixture companion test imports the owning module. No manifest dependencies were added. The image paging test is declared in a separate test module at its existing taxonomy node, retaining its body and adjusting only the relative fixture path.

After both changes, the actual Rust source-closure scanner with an empty cfg reports editor 261046 bytes / 15 files and interaction 159109 bytes / 23 files, within the 262144-byte / 32-file cap. The editor margin is 1098 bytes. This is an advisory closure check; the exact compiler cfg and full planning build remain authoritative. Native lane artifacts needed for the previous isolated type check were reclaimed, and the full component build was not run by this agent.
