# W4-5: the large attachment and font that never finish (2026-12-25)

Nothing is compiled. Browser runs: `probe-attach.ts` against `127.0.0.1:6265` (start page hash 6748ba48e543).

## Cause

**The command is slow and then throttled. It was not seen to loop.**

| Fact | Proof |
| --- | --- |
| A picked file crosses as a data URL in 32 KiB chunks; the guest reassembles it and the **last chunk's command processes the whole file** | `🎞️media-jobs/🦀️.rs` (ImportStaging), `🚦️actions/🦀️.rs:284,391` (read) |
| 866/96 and 802/16 are that last command | ceiling = pages × 2 × 8. 1 MiB: last chunk 21,885 characters = 6 pages of 4 KiB = 96. Font (589,900 B): last chunk 127 characters = 1 page = 16 (computed from the file) |
| The ceiling is exceeded on purpose | `🔁️turn-settle/🟦️.ts:74-77`: `more-work` continues regardless of ceiling and wall |
| After 15 s without a visible effect the shell pauses 50, 100, 200, 250 ms between continuations, although the guest is working | `🚚️handle-turn-drive/🟦️.ts:605-619`: fuel used is not "observable". Measured with 1 MiB: turn 1288 at 8 s, 2934 at 30 s, 3388 at 140 s (about 4 per s, about 5 ms of work each) |
| Save fails because it waits behind the lane | the lane is held by that command (measured: no download in 60 s) |
| Inferred | processing a large assembled argument is super-linear in the guest (64 and 128 KiB finish it in under 3 s, 1 MiB not in 150 s). Which stage is slow is not identified |
| Not proved | that 1 MiB ever completes; why Save after a successful 40 KiB attachment also gave no download in 60 s (same pacing in the console, cause not traced) |

**The stall watch is not quiet.** The console line is the watch itself. From 10 s the page shows "… has not answered “attachment” for N s — later input waits for it.", a Cancel button and a progress bar (screenshot `🗑️generated/attach-probe/attach-1024k.png`). It is a `role=status` band (`🏛️ShellHost/🟦️.tsx:307-335`), not a transient notice, so sweeps that read notices do not see it. Its counter is fuel used, so it cannot tell a spinning guest from a working one.

## The actor death (a different failure, same area)

| Size (KiB) | Result |
| --- | --- |
| 16 | attached in 2.5 s |
| 40 | attached in 4 s; the following Save failed |
| 64, 128 | after 2.8 s `OwnershipLimit: command wire exceeds its declared maximum`, then `actor-poll.terminal`; only "could not be opened as a document" |
| 1024 | not finished in 150 s (see above) |

- `RUNTIME_COMMAND_WIRE_MAXIMUM` = 65,536 (`📜️declaration/👷️job/🎮️command/🧬️op-binary/🦀️.rs:21`, checked at `:57`). PDF declares no own producer.
- **The raise to 8 MiB is not in the live tree** (checked 01:17). A second copy of the number: `🎮️command/🎟️typed/🏃️runtime/limit.json` (`ordinaryBytes`) and `limit.schema.json` (test fixtures of the same constant). No shell, worker or WIT copy of this limit was found (searched for 65536 / 65_536 / 64 * 1024).
- The 1 MiB command has not reached that check yet. Once the processing finishes it would hit it, and the actor would die.
- A semantic turn error ends the actor (`🧵️shard-worker-source/📨️message-handler/🟦️.ts:263-266,118`). The same mechanism kills the merge case (`../merge/REPORT.md`). The font and attachment hangs are not that: no fault in their consoles.

## One cause for both hangs

Yes: attachment and font are the same (large assembled import argument, processed slowly, throttled). Neither was shown to reach the store, so it is **not** shown to be the 256 KiB edit message.

For agent a404a8986f3a0011c: an edit-size refusal must also cover **job publications** (`embed-font` and other tool jobs go through `publish_mounted_typed_operation_unit`), not only plain commands. It will not be reached while the hang above is unfixed.

## Patches (none compiled)

| File | Content | Owner |
| --- | --- | --- |
| `0-handover-edit-bound.patch` | refuse when the one-batch bound is hit during preparation (diff, inverse, all rows), notice text with the 256 KB limit, EN/DE | hand over to a404a8986f3a0011c |
| `1-too-large-file-refused.patch` | a reassembled import above 8 MiB - 4 KiB is refused with `file-import.too-large` before anything is built; base: live + `../merge/1-…` | framework |
| `2-shared-import-failed-wording.patch` | "could not be added or opened" instead of "could not be opened as a document" (shared shell, not PDF) | Note |
| `3-shared-working-command-is-not-throttled.patch` | a turn that used fuel counts as progress, so no backoff (one line) | Note |

Patch 3 makes a working command run at full speed; a blocked guest that burns fuel then also runs at full speed until cancelled. Measure idle-turn fuel before accepting. It does not make the guest's processing fast.

## Splitting into several operations (request 3)

Not done. It needs the atomic route of `../atomic/DESIGN.md`, a larger row limit (an attachment is one row), and the command and processing limits above. Not realistic before release. Realistic after the command raise and the store limit: about 190 KiB per attachment.

## Sweep for the next build (one command)

```sh
cd "<ticket folder>" && PDF_BROWSER_SLOTS=3 PDF_PANE_URL=http://127.0.0.1:6265/ sh run-one.sh attach-sweep WAVE-4/large-edits/probe-attach
```

Sizes 16, 64, 128, 200, 256, 512, 1024 KiB; screenshot at 10 s; Cancel at 100 s if the band is up, then Save. `ATTACH_BOUND_MS`, `ATTACH_CANCEL_AT_S` change the bounds. It does not cover the font.

## The cancelled work carried on (trace, site-6, 1 MiB attachment, Cancel at 20 s)

`🗑️generated/s6-cancel/console-1024k.log`, seconds from picking the file:

| t | Event |
| --- | --- |
| +7.9 | `attachment` holds `stdio-pdf#2`'s lane, continuation 1059/96 |
| +20.1 | person cancels; the band goes away, notice "could not be opened as a document" |
| +25.2 | the next internal command, **`hostEvent`**, holds the lane, continuation 1024/16, `more-work`, `command-pending` |
| +46.7 | `[actor] original-turn.semantic OwnershipLimit: command wire exceeds its declared maximum` (the cancelled attachment's own check), then `plugin.actor-instance-lost`; `hostEvent` and two `noteShellCommand` inputs refused `plugin actor stdio-pdf#2 disposed` |
| +46.7 | the Save made at that moment fails: `file-save-failed … actor disposed` |

**Defect for the round after the release:** a cancelled command stays mounted in the guest; the shell has no way to tell the guest to drop it, so the next command drives it on. The guest also needs to settle a refused command without ending the actor, and to release a string above 524,288 bytes in several steps (`🌱️value/♻️retirement:341,353`, read by agent aa63f6c3a257be2a6, not verified here).

## Cancel since the choice (TypeScript, live)

Cancel keeps the lane, drives the guest for at most 5 s, and ends quietly when the command completes or its counters stand still for 1.5 s. Otherwise the band asks: Reopen (the lost-shard path: `terminate`, `rebuild`, `handlePluginShardLost`; no file of the reopening owner changed) or Keep waiting. Nothing enters the lane while it asks. Loads get no choice. Law: `⏱️command-stall/🔣️cancel.json` and its tests. Two limits: during the 5 s probe the guest keeps working, so it can still complete and apply the edit; and reopening replaces the whole worker shard, so other programs on that shard are restored from their checkpoints.

## Who else trusts "saved" (`persisted && pendingMutations == 0`)

**The flag says nothing about an edit still inside the editor.** The store worker counts an edit only once the editor has handed it over (`👷️worker/♻️artifact-lifecycle/🟦️.ts:171-172`). Between applying an edit and handing it over the status stays "saved"; normally that is a moment, behind a long command it lasts as long as the command. By reading, not measured. Paths below are under `🧱️elements/` unless said.

| Place (file:line) | What the person sees / what is decided | Wrong with an edit still in the editor? |
| --- | --- | --- |
| `🏛️ShellHost/🚪️program-retirement/🧹️unload/🟦️.tsx:15,21` with `🚪️close-guard/🟦️.tsx:74-82` | whether closing or reloading the tab warns | **Yes, the everyday case**: no warning, the edit is lost |
| `🏛️ShellHost/🗄️shell-uri-documents/🟠️close-document/🟦️.ts:164-176` | close a document at once, or wait and ask | **Yes**: closes at once without asking |
| `🏛️ShellHost/🚪️close-guard/🟦️.tsx:60` (marker in mode windows) | the unsaved marker | Yes: no marker |
| `🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts:593-600`, `✅️check-in-sync/🔶️host-mode/🟦️.tsx:57` | sync pill "Persisted" | Yes: claims persisted |
| `🔄️ShellSync/🟦️.tsx:89` | "saved / unsaved" line | Yes: says saved |
| `🏛️ShellHost/🧵️backbone-worker/📬️document-event-messages/🟦️.ts:51,63` | tells waiting document operations (stored copy, catalog) that the document is persisted | Yes: they may proceed without the edit |
| `👷️worker/📌️document-check-in/🟦️.ts:77` | whether a hub check-in may start | Partly: the check-in misses the edit, a later one takes it |
| `👷️worker/♻️artifact-lifecycle/🟦️.ts:128-135`, `📁️folder/✍️write/🟦️.ts:148` | wait for the folder before closing a document | Yes: does not wait for it |
| `🏛️ShellHost/🧭️pinned-chrome/🟦️.tsx:101-112` (question on New) | "Save first?" from history entries after the last file save, not from the flag | Partly: an edit whose history entry is not yet shown is not asked about |
| `🏛️ShellHost/💽️browser-documents/🟦️.tsx:418-431` (**Note's**) pagehide, beforeunload, hidden | commits an unfinished text field; beforeunload also warns | Warns for a draft being typed. Says nothing about a committed edit in flight; on pagehide the commit it starts is unlikely to be stored |
| `…/💽️browser-documents/🟦️.tsx:583` (**Note's**) | the tab-conflict band | No: reads only a write failure |
| `…/💽️browser-documents/🟦️.tsx:571,673-681` (**Note's**) delete | always asks | No |
| opening watchdog, `…/💽️browser-documents/🟦️.tsx:100,133` (**Note's**) retry/save | during loading | No: not from the flag |
| Cancel band (`⏱️command-stall`) | loss statement | Fixed: never reassures |

**Long-term fix (not built):** the editor must tell the shell that it holds an edit (dirty at apply, clean at hand-over), and every row above reads `store saved AND editor holds nothing`. One place, `deriveSavedStateV1`, plus one signal from the typed-operation pump; a cheap stopgap in the shell is "unsaved while a command or typed operation of that instance is running".

## Saved state since the fix (TypeScript, live)

`deriveSavedStateV1` (`🛠️ShellHelpers/💾️saved-state/🟦️.ts`) reads what the editor holds: `editorCustodyV1` begins at an accepted editing command (not view-only, not selection, hover or pointer move), ends when its work and the typed-operation drain ended, and then waits for the store's next "persisted, nothing pending" report, at most 1 s. A dead editor gives "unsaved" with `editor-lost` until the next accepted edit. Surfaces get it once, in `✅️check-in-sync/🟦️.tsx` (marker, pill, sync line, unload guard) and in close-document; New's question takes `held`. The marker and pill lag 300 ms, the guards do not.

Stopgap, not a receipt chain: the shell cannot tie one command to one stored revision. After 1 s without a report it counts as saved. Text drafts stay with Note's `commitPendingDraftV1`; nothing more can be handed over at pagehide. Law: `💾️saved-state/🧪️tests` (19 cases). `folder-write-waits-NOTE.patch`: the folder's close wait also counts messages still being taken in.

Browser, site with the Cancel choice (`probe-cancel.ts`, 2 rounds, both pass): edit saved, edit 1.1 s before the attach, Cancel, asked after 5.3 s, Keep waiting, Cancel, Reopen, Save read by PyMuPDF: all earlier edits and the last-second edit present, no attachment.
