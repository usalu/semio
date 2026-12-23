# Is the user told when a gesture is refused? (part C, 2026-12-22)

From reading source. Line numbers are of the stage `Z/atomic-gesture/tree` (else live). `M` = `🧰️framework/🛍️products/💻️os/🔨️modules`,
`S` = `M/📺️renderer/🧑‍🎨engine/🧱️elements`, `W` = `S/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging`, `K` = `🧰️framework/🔨️modules/🎠️kernel`.
Nothing was compiled; no shell was run.

## Before

| Case | Told? | What the user got | Why |
|---|---|---|---|
| (a) First apply, batched publication | **No** | "The result of an operation could not be shown in time" | The leaf code was dropped at `M/🏪️store/📬️paged-one-item/❄️cold-apply/🦀️.rs:234`; the operation faulted `interactive-job.publication-stalled` (`M/🔌️plugin/🧵️instance/👷️jobs/📥️staging/🧾️typed-operations`), and that code has its own notice. |
| (b) First apply, `ArtifactCommand::Apply` | **No** | React: "Change rejected" + generic body. wgpu: "Change rejected: app.command.rejected: …" (raw English) | `record_rejected_dispatch` set no causes and no operation (`…/📨️dispatch/🦀️.rs:37`). |
| (c) Own earlier edit dropped on replay (gesture or single op) | **No** | History row severity only | Report replay records messages; nothing raises a notice. |
| (d) Hub refuses the gesture | Yes, without the operation name | `commandRejectionNoticeV1` (`S/🏛️ShellHost/🧵️backbone-worker/📬️document-event-messages/🟦️.ts:183`), wgpu `command_rejection_notice` (`W/🖐️pointer/🎬️shell-actions/🦀️.rs:216`), en/de | Author only: the hub relays nothing (`P/work/hub-refusal.md`). |
| (e) Remote gesture dropped here | **No** | History row only | Quarantine: React badge, no notice; wgpu nothing. |

Language everywhere: the shell's locale (en/de), no default.

## After (with the converging store rule, `replica-convergence.md`: refused edits stay in the log as no-ops)

| Case | Path | Sentence (en; de exists for each) |
|---|---|---|
| (a) first apply, batched | cold-apply puts the outcome code in the refusal → typed-operations faults with it and `operationEn`/`operationDe` → kernel `fault_notice` composes | "“Insert cell” was not applied. The target no longer exists." |
| (b) `ArtifactCommand::Apply` | `record_rejected_dispatch` sets the cause and operation params → same composer | same |
| (c) author, gesture and single op | shell compares rows (React `applyHistoryPatch`, wgpu `fold_history_patch_telling`); local only, no protocol message; patches are pushed after remote ingest | "Your change “Set cell” is no longer applied because the document changed before it. …" |
| (d) hub lacks part of a gesture | `commandRejectionNoticeV1`, wgpu `command_rejection_notice` | "The server did not take this change: part of it was missing. Nothing of it was saved." |
| (e) receiver | same row comparison | "Another user’s change “Insert cell” could not be applied here. …" |
| Waiting gesture | `HistoryPatch.waiting`, gated on `waiting_gestures_revision()`; React `HistoryWaitingStatus`, wgpu reprojection band | "Receiving a change from Bo: 2 of 3 parts." after 500 ms; after 15 s without a part "… is incomplete …". Name from presence, else "another user". |

Author and receiver: one notice each per drop. The separate quarantine notice and the merge notice's "changes no longer apply" are
removed; the merge notice now announces warnings only. Once per edit and app session.

## Conflict records: one verb

A record can only be dismissed. `ConflictResolution` is gone, `ConflictStatus` is `Open | Dismissed`, the app command is
`DismissConflict { conflict_id }` (tag 26, no resolution byte), the store command ordinal 16 carries the id alone, the shell command is
`dismissConflict` (not destructive), the MCP tool is `conflict_dismiss` with no approval. The app channel version was not bumped:
guests and hosts must be rebuilt together.

## Once per drop

A dismissed record silences its edit (`HistoryPatch.dismissed`); otherwise it is told once per app session, several in one notice.

## Actor identity across a reload (traced in part)

| Setup | Document actor | Survives reload | Author told after reload |
|---|---|---|---|
| Browser React without hub (local, folder) | `local` (`S/🔌️PluginRuntime/🔗️channel-adapter/🟦️.ts:54`) | yes | yes |
| wgpu browser | `local` (`🌉️ProgramBridge/…/📡️js-calls-and-operation-publications/🦀️.rs:295`) | yes | yes |
| wgpu native | guest default `local` (`create_app` passes none); read, not traced into the host | yes, inferred | yes, inferred |
| React, signed in to a hub | `user:{userId}#{random per tab}` (`🪪️identity-and-directory-state/🟦️.ts:56`) | only the `user:{userId}` part | yes: notices compare that part |
| React hub host, not signed in or session refused | `client-{random per tab}` | no, and no persisted identity exists | **no** |

With the constant `local`, two people sharing one folder document are indistinguishable: each is told of the other's dropped edit as
their own.

## Open

1. A dismissal lasts as long as the local envelope that holds the record. A document bootstrapped from a hub without it, or a drop that
   arrives as loaded history (records are derived on remote ingest only), has no record: it is told once per session and cannot be
   dismissed until a record exists.
2. Composed member stores are covered only where their mutations sit on a document row with an `editId`.
3. A hub refusal other than `hub.gesture-incomplete` names no operation.
