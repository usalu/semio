# A 3 to 16 MB edit announced in batches on a local browser document

Read on the live tree with patch 2 assumed. Nothing was run.
`M` = `🧰️framework/🛍️products/💻️os/🔨️modules`, `W` = `M/🏪️store/👷️worker`, `E` = `M/🏪️store/⚙️engine`.

## Answers

| Question | Answer | Where | Status |
| --- | --- | --- | --- |
| Is the publication refused or the actor killed? | No. A full guest channel is backpressure: the unsent batches are put back and no error is raised | `M/🏪️store/🔗️backbone/🦀️.rs:298,307`; `E/🎞️live/…/🛰️history-lane-commands-and-outbound/🦀️.rs:305-325` | proved |
| How much leaves at once? | At most 64 messages or 1,048,576 bytes; the reactor drains the channel after each kernel turn | `📡️replication/🔗️causal/🦀️.rs:852`; `M/🔌️plugin/⚛️reactor/🔄️turn/🌀️poll-kernel-turn/🦀️.rs:132` | proved |
| Does the rest follow by itself? | Only while something flushes again: the remaining units of the same publication (`…/🏃️mounted-run-and-pump/🦀️.rs:340-345`), the next edit, undo, or an inbound merge. No timer or wake re-offers it | same | inferred (no other caller found) |
| Does the next edit or Save wait? | No. A new edit appends behind the backlog; Save exports the guest's state, which already holds the whole edit | `flush_outbound` as above | proved for the queue, inferred for Save |
| Who acknowledges on a local document? | No hub. The worker releases its held envelopes when the folder (browser record) write that covers them succeeds | `W/📁️folder/✍️write/🟦️.ts:100-105`; `W/📮️hub-outbox/🟦️.ts:114` | proved |
| What if more than 1 MiB arrives before that write? | The worker refuses the batch with `local.backbone-capacity`, the person sees a refusal notice although the edit is applied and will be saved, and the batch is not posted to other tabs | `W/♻️artifact-lifecycle/🟦️.ts:156-160`; `W/📮️hub-outbox/🟦️.ts:106`; `…/📬️document-event-messages/🟦️.ts:210-214` | proved code path; that it happens for a large edit is inferred |
| Record written at the end or after every batch? | Neither: every sent message asks for a save, but saves are single-flight with one trailing save, so a burst gives about two full-archive writes, not thirty. Each is a complete archive because the edit is committed before the first send | `…/🏛️ShellHost/🔒️identity-document-ports/📎️hub-port-and-document-backbone/🟦️.ts:205`; `…/🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts` (`FolderArchivePersistenceV1`); `W/📁️folder/✍️write/🟦️.ts:53-72` | proved coalescing; the count is inferred |
| Second tab of the same document? | It receives only the batches the first tab's worker admitted, each envelope as its own edit, so it can hold part of the edit until the rest is sent or it reloads the stored archive | `W/♻️artifact-lifecycle/🟦️.ts:173`; `W/🚪️artifact-open/🟦️.ts:26-45` | proved relay; convergence by archive reload not traced |

## Verdict
The stored record is safe and the editor stays usable. Two things break: a false refusal notice (and missing batches in other tabs), and a backlog that stays in the guest until the next command.

## Fix
`4-shared-local-burst-is-not-refused.patch` (shared, for Note; independent of the other patches): the retention bound applies only to a document with a hub. A local document waits for no acknowledgement, so refusing protects nothing. It adds a worker law: 40 operations of 110 KB on a document without hub, none refused, all posted. Not run.

Patch 2 does not change.

## Not fixed: the backlog
It needs the publication to stay pending while the store still holds unsent operations, or a flush when the channel has been drained. Both are in the plugin pump and need a compiled law with a saturating channel; a wrong condition there hangs the publication, so it was not written blind.

## The requested native law
Not written. "Exactly one record write" is not a property of the current design (about two, see above), and record writes happen in the TypeScript worker, not in the native store. A native law for "4 MB in 110 KB operations completes and the next edit works" needs a store vocabulary with byte payloads and a bounded actor channel; the existing demo vocabulary and `ChannelBackbone` have neither.
