# Package B: the command lane during a file import (2026-12-23)

Patch: `import-lane.patch`. **Not applied, not typechecked** (framework on hold). `import-lane.v1.patch` is superseded.

**Order:** `HOST-SUITES/host-fault-effect.patch`, `IMPORT-SAFETY/import-safety.patch`, two further changes, this patch, and `IMPORT-SAFETY/receipt-race.patch` (Rust). It reads `semantics.execution.viewOnly`, which `import-safety.patch` adds to the generated types.

## Premise: one window per actor
`createApp` names the actor `${pluginId}#${instanceId}` (`🧩️module-loader/🟦️.ts:116`) and is the only place that binds an instance to an actor. The shard client refuses a second instance on one activation (`🎭️actor/📮️shard-client/🚪️instance-lifecycle/🟦️.ts:21`). The `#request` actor opens no instance; shard loss only releases. So the lane holds only calls of the importing window, and there is nothing for other instances.

## Behaviour
From the start of a file import until it ends, a call of the importing window is one of three things. Both import routes count: the paged one (`openNaturalSource`) and the one-command `MediaIn` for small files.

| Runs between steps | Refused at once | Waits for the import |
| --- | --- | --- |
| operation cancel, the six framework interaction verbs, UI refresh, verbs that are `viewOnly` in all their declarations | every other verb (unknown, clipboard, `copy` included), every other command kind not listed below, a second import | calls without a user edit |

A refusal is the existing `document.loading` fault, `retryable: false`, answered as the guest would answer it: an `Error` frame to the command's sequence. It never reaches the guest and is never repeated. Calls already queued when the import starts are refused too; one already running is not touched.

**What waits, and why** (anything unclear is refused):
| Call | Why it carries no user edit |
| --- | --- |
| `ReadDocumentIdentity`, `ReadDocument`, `ReadConfig`, `ReadWindowConfigs`, `ReadChildren`, `ReadChildHeads`, `ReadDraft`, `ReadState`, `ReadHistory`, `readConflicts`, `LocalInteractionQuery`, `ContextMenu` | reads |
| `ReadDocumentArchive` (save), `MediaOut`, `MediaFingerprint`, the media export and projection capture families | saves and exports |
| `PollDocumentArchiveLoad`, `AcknowledgeDocumentArchiveLoad`, `CancelDocumentArchiveLoad`, `transactionRollback` | bookkeeping and cancels of earlier work |
| `presence` | other people's cursors |
| timers, job completion and steps, extension completion, document-port settle, host receipts, operation drain, document query, original-media exchange already open | started by the host or by work accepted earlier; the new-exchange door is refused |

Refused command kinds: `ConfigCommand`, `CommandText`, `ArtifactCommand`, `PureCommand`, `ApplyEnvelopes`, `ApplyViewOps`, `LoadDocumentArchive`, `MergeDocumentArchive`, `LoadConfig`, `LoadWindowConfig`, `LoadChildren`, `MediaIn`, `openArtifact`, `setDefaultApp`, `clearDefaultApp`, `setMergePolicy`, `resolveConflict`, `transactionPrepare`, `Commit`, `Undo`, `Redo`, and any kind added later. `openOriginalMediaIngress` and a second `openNaturalSource` throw the same fault.

Between the steps of a paged import: pending cancels run, the guest gets the acknowledgements it is owed (at most 4 turns), then **one** waiting view call runs. Unserved ones go back to the lane when the crossing ends. The stall deadline is extended by the time each boundary takes. A one-command import has no steps: view calls wait for it, as before.

## Does B widen the wrong-document gap?
No, it narrows it. The gap is an edit decided on one document and applied to another.
- **Before B:** an edit of the importing window waited in the lane, or ran between two pages, and was then applied to the imported document. After B it is refused. Tests "an edit is refused once…", "…queued just before the lane is taken…", "…small enough for one command…"; on the base without B they fail.
- **Right after the import** an edit runs on the new document ("an edit right after the import ended…").
- **Between pages** B admits only calls that cannot edit; `IMPORT-SAFETY` refuses the same in the guest.
- **The shell neither parks nor repeats.** Its load gate is started only by the document backbone load (`🏛️ShellHost/🔒️identity-document-ports/📎️hub-port-and-document-backbone/🟦️.ts:243`), never by a file import, so `documentLoadWaitPolicyV1` does not defer for one. `dispatchAfterDocumentLoadV1` repeats only a `retryable: true` refusal, once; ours is `false` (test "the shell's load wait neither parks nor repeats…"). No shell change is needed.
- **Reach today:** the shell publishes a new window only after the import (`📤️document-transfer-tabs/🔶️scope/🟦️.tsx`: create, import, commit), so this concerns agents, host effects and imports into a shown window.
- **Still open, unchanged by B:** a call served between `createApp` and the start of the import acts on the placeholder document; a delayed `dispatchAction` is judged when it fires, not when it was scheduled; waiting host work (above) runs on the imported document.

## Isolation
| Hazard | Measure |
| --- | --- |
| The guest emits the receipt **once**, possibly on the turn of a refresh or view call | The import observes every turn of its actor and keeps its own receipt (owner and seq) |
| Result or fault reaching the wrong call | A waiting call runs its own closure; only its own promise is settled |
| The import's fault page arrives on another call's turn | The import claims its operation before letting a call in, so the page is parked for it |
| A leftover command fault reaches an import turn | Faults with another seq are ignored |
| A view call's operation publishes its first page after the call returned | The call reserves the operation its reply names; no other call can adopt it |
| A draining refresh takes over the decode | The running call counts as queued, so the settle hands back |

## Which operation is the import's
The guest tells the host nothing about it: every natural-source loan says `operationId` 1. The rule works from the other side. A command's reply names the operation it started (`output.operationId` and `generation`). A call that may run beside an import reserves that operation before it returns, so later pages of it are never adopted by the import or another call. A late fault then takes the existing path of an unowned fault: the waiting input is settled and the shell shows one notice (the dispatch path marks the refusal as already told).

This is exact for the typed and reserved command routes, and for forwarded view verbs, which travel as `Effect::DispatchAction` and come back as commands with their own reply. I did not trace in the guest whether any framework interaction verb starts an operation without naming it.

## No time bound for one long call (deliberate)
The turn dispatcher would allow the import to submit turns while a call is open. The protocol does not: a turn's command status, reply effects and frames carry no addressee, so the import's turns would consume the open command's completion and reply. A long call also does not stop the decode, because the guest advances it on every turn without a command page, including the call's own turns.

**Worst case:** the host notices publication, and sends the next page or cancel, only after the call ends. A call that only waits host-side, or steps a reserved job without turns, stalls the decode for that long. A command that never completes runs as long as the guest answers `more-work` (the decode itself does), then up to the existing command ceiling or 300 s of idle wall. The command stall watch lets the person cancel it; the import's deadline does not count this time. View-only verbs should start no jobs.

## Tests
`natural-source-gap.test.ts` with `natural-source-gap-cases.json`: 29 schedules, one deadline test and one shell load-gate test, driving the real turn pump, dispatcher and typed-operation router against a scripted guest. The guest models `receipt-race.patch`: the receipt waits as long as a command is owned (cases with 20 and 1,000 turns).

Temporary copies, pinned bun, one file at a time (`turn-dispatch`, `handle-turn-drive`, `typed-result`, `turn-settle`):

| | pass | fail | errors |
| --- | --- | --- | --- |
| existing tests, base without this patch | 84 | 1 | 1 |
| existing tests, patched | 84 | 1 | 1 |
| new file, base without this patch | 3 | 28 | |
| new file, patched | 31 | 0 (3 runs) | |

The failure and the error are both in `surface-view-receipts.test.ts`. The 3 passes on the base are guards that already hold. Removing the running-call count, the receipt observer, the reservation, the refusal or the re-sorting of queued calls makes tests fail.

## Files (6, under `…/🧱️elements/🔌️PluginRuntime`)
- `🧵️turn-dispatch/🟦️.ts`: the gap, the import rule and refusal, the receipt observer
- `🚚️handle-turn-drive/🟦️.ts`: the rule, refusal answer and reservation at the command call, both import routes, the step boundary
- `📬️typed-result/🟦️.ts`: reserved operations
- `🚚️handle-turn-drive/natural-source-exchange.ts`: deadline
- `🚚️handle-turn-drive/natural-source-gap.test.ts`, `natural-source-gap-cases.json`: new

## A command whose next page never arrives
The guest keeps it owned until the window closes, and `receipt-race.patch` then holds both the import's receipts and its control events. The host's own command wait (`COMMAND_INGRESS_IDLE_WALL_MS`, 300 s) ends the host call but releases nothing in the guest. The import ends by its own stall deadline: `PUBLICATION_STALL_MS` (30 minutes) while decoding, `PAGE_STALL_MS` (5 minutes) on prepare, begin or a page, with `natural-source.ack-stalled`. Its cancel is held too, so that error, or a person's cancel, appears up to 5 minutes later. Retiring the instance releases everything. A view-only command is normally a single page, so this needs a host failure between two pages.

## Open doubts
1. A `viewOnly` save-like verb does not exist today; an export or save dispatched as an action is refused, not delayed, unlike the wire commands above.
2. Vitest suites that use these functions were not run.

## Only a browser run can show
**No unit test shows real worker timing.** Open: whether scroll and zoom feel responsive during a large decode (at most one call per import step); how much the calls slow the import; how long one call really takes while the guest shares its fuel with the decode; whether view verbs behave on the still-empty document.
