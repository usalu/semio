# Atomic gestures in the event-sourced store: ready to compile (stage `Z/atomic-gesture`, 2026-12-23)

**Nothing is compiled and no Rust law has run.** Base: live tree of 2026-12-23, no drift at the last check. 354 files: 34 new, 7 deleted. Every changed file was reviewed by an agent that did not write it (`review-atomic-gesture-1..5.md`); last small fixes of reviewer 5 were not reviewed again.
Order of compiling, likely first errors and test targets: end of `review-atomic-gesture-5.md`. Registration, lock rows and work at landing: `Z/atomic-gesture/registration.md`.

## What it does now

| Topic | Result |
|---|---|
| Gesture | n >= 2 operations travel as `{edit}#{pos}/{n}`, are sent, admitted, refused, withdrawn, loaded and previewed whole; one refused operation drops the edit with `mutation.group-refused` |
| Replicas | the document is a function of the SET of events; a refused edit stays in the log and does nothing; conflicts are derived records with one verb, Dismiss (`replica-convergence.md`) |
| Undo | skips edits without effect |
| Limits | document: no limit of 8,192 operations any more; gesture: 960 KiB, 252 KiB per operation, 8,192 target segments, refused before it is recorded |
| Messages | en and de, once per edit, in React and wgpu; waiting, blocked and incomplete changes and unsent changes are shown (`refused-gesture-message.md`) |
| Outage | transient hub refusals are resent in order; a failed log write is never acknowledged; the hub closes and reopens a document after a disk fault; a rebuilt client keeps catch-up operations |

## Evidence that ran
Eight Python models and oracles agree with their fixtures (among them 256 gesture deliveries and 20,571 deliveries of 202 event sets), the small bun tests of the changed TypeScript pass, all Rust files parse.

## Open
1. Approvals of one document can stay refused until the hub restarts, if a disk fault hits while an approval is in the phases Recovery, Assembly or Journal. Needs the owner of the committer.
2. Without a folder or browser storage, unsent edits live in memory only: `unsent-edits.md`, stage `Z/shared-folder`.
3. Gestures of other plugins above the size limit (large images, video frames, thousands of deleted objects): list in the report of part B, repeated in `slice-multi-user.md`.
4. A browser tab at a hub without sign-in has a new identity after a reload, so its author is not told about a later refusal.
5. At landing: app channel version, MCP schema mirror, merge of the files shared with integration-7 and -8 (`review-atomic-gesture-4.md`), 182 lock files.

## History of this file
The first version described the uncompiled first implementation; its corrections to `undo-atomicity.md` still hold:

Confirmed:
- Undo and redo author one `Revert` / `Reinstate` naming every operation; no inverse guard runs.
- The sender emits one envelope per operation and a receiver made one edit per envelope.
- Report replay judged each operation alone.

Corrected:
- A multi-operation commit already carried a `TransactionRef` and member ids `{group}#{pos}` (no count), and was announced
  as a whole. Only the count and the receiving side were missing.
- `replay_mutations` (`ArtifactCommand::Apply`) derived member ids from the first operation's hash, not the edit id.
- Merge replay was already atomic per edit (a candidate per edit, quarantine on rejection). Only Report replay, the
  messageless folds and the split into single-operation edits on ingest were not.
- The atomic backbone frame was not used: it is tied to the `original-media` tool, bounded at 2 MiB and refuses a rejected
  edit with an error instead of recording it.
